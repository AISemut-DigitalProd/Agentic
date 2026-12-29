use std::sync::Arc;

use serde_json::Value;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use crate::auth::authorize;
use crate::http::{HttpRequest, RequestError, read_request, write_payload, write_response};
use crate::limits::{BUSY_MESSAGE, Limits, READ_TIMEOUT_MESSAGE, TASK_TIMEOUT_MESSAGE};
use crate::openai::{completion_response, error_body, task_from_request};
use crate::reply::{Reply, reply, unix_seconds};
use crate::runner::TaskRunner;
use crate::sse::render_stream;

pub const COMPLETIONS_PATH: &str = "/v1/chat/completions";
pub(crate) const POST: &str = "POST";
const INVALID_REQUEST: &str = "invalid_request_error";
const AUTH_ERROR: &str = "authentication_error";
const SERVER_ERROR: &str = "server_error";
const NOT_FOUND_ERROR: &str = "not_found";
const COMPLETION_ID_PREFIX: &str = "chatcmpl-";
pub(crate) const STREAM_FIELD: &str = "stream";

fn wants_stream(payload: &Value) -> bool {
    payload[STREAM_FIELD] == Value::Bool(true)
}

pub async fn handle(request: &HttpRequest, token: &str, runner: &dyn TaskRunner) -> Reply {
    if request.method != POST || request.path != COMPLETIONS_PATH {
        let body = error_body("unknown route", NOT_FOUND_ERROR);
        return reply(404, "Not Found", body);
    }
    if !authorize(request.authorization.as_deref(), token) {
        let body = error_body("invalid bearer token", AUTH_ERROR);
        return reply(401, "Unauthorized", body);
    }
    let Ok(payload) = serde_json::from_slice::<Value>(&request.body) else {
        let body = error_body("body is not valid JSON", INVALID_REQUEST);
        return reply(400, "Bad Request", body);
    };
    let task = match task_from_request(&payload) {
        Ok(task) => task,
        Err(message) => return reply(400, "Bad Request", error_body(&message, INVALID_REQUEST)),
    };
    match runner.run(&task).await {
        Ok(text) => {
            let created = unix_seconds();
            let id = format!("{COMPLETION_ID_PREFIX}{created}");
            Reply {
                stream: wants_stream(&payload),
                ..reply(
                    200,
                    "OK",
                    completion_response(&payload, &text, &id, created),
                )
            }
        }
        Err(message) => reply(
            500,
            "Internal Server Error",
            error_body(&message, SERVER_ERROR),
        ),
    }
}

async fn read_and_handle(
    read_half: tokio::net::tcp::ReadHalf<'_>,
    token: &str,
    runner: &dyn TaskRunner,
    limits: Limits,
) -> Reply {
    let request = match timeout(limits.read_timeout, read_request(read_half)).await {
        Err(_) => {
            let body = error_body(READ_TIMEOUT_MESSAGE, INVALID_REQUEST);
            return reply(408, "Request Timeout", body);
        }
        Ok(Err(RequestError::HeadersTooLarge)) => {
            let body = error_body(RequestError::HeadersTooLarge.message(), INVALID_REQUEST);
            return reply(431, "Request Header Fields Too Large", body);
        }
        Ok(Err(error)) => {
            return reply(
                400,
                "Bad Request",
                error_body(error.message(), INVALID_REQUEST),
            );
        }
        Ok(Ok(request)) => request,
    };
    match timeout(limits.task_timeout, handle(&request, token, runner)).await {
        Ok(outcome) => outcome,
        Err(_) => {
            let body = error_body(TASK_TIMEOUT_MESSAGE, SERVER_ERROR);
            reply(504, "Gateway Timeout", body)
        }
    }
}

async fn serve_connection(
    mut stream: TcpStream,
    token: &str,
    runner: &dyn TaskRunner,
    limits: Limits,
) {
    let (read_half, mut write_half) = stream.split();
    let outcome = read_and_handle(read_half, token, runner, limits).await;
    if outcome.stream {
        let payload = render_stream(outcome.status, outcome.reason, &outcome.body);
        let _ = write_payload(&mut write_half, &payload).await;
        return;
    }
    let _ = write_response(
        &mut write_half,
        outcome.status,
        outcome.reason,
        &outcome.body.to_string(),
    )
    .await;
}

async fn reject_busy(mut stream: TcpStream, limits: Limits) {
    let body = error_body(BUSY_MESSAGE, SERVER_ERROR).to_string();
    let write = write_response(&mut stream, 503, "Service Unavailable", &body);
    let _ = timeout(limits.read_timeout, write).await;
}

pub async fn serve_with_limits(
    listener: TcpListener,
    token: String,
    runner: Arc<dyn TaskRunner>,
    limits: Limits,
) {
    let token: Arc<str> = token.into();
    let slots = Arc::new(Semaphore::new(limits.max_connections));
    while let Ok((stream, _)) = listener.accept().await {
        let Ok(permit) = Arc::clone(&slots).try_acquire_owned() else {
            tokio::spawn(reject_busy(stream, limits));
            continue;
        };
        let token = Arc::clone(&token);
        let runner = Arc::clone(&runner);
        tokio::spawn(async move {
            serve_connection(stream, &token, runner.as_ref(), limits).await;
            drop(permit);
        });
    }
}

pub async fn serve(listener: TcpListener, token: String, runner: Arc<dyn TaskRunner>) {
    serve_with_limits(listener, token, runner, Limits::default()).await
}
