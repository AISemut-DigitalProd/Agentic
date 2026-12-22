use agentic_core::mcp::{METHOD_NOT_FOUND, PROTOCOL_VERSION};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::runner::TaskRunner;

pub const SERVER_NAME: &str = "agentic";
pub const SERVER_VERSION: &str = "0.1";
pub const RUN_TASK_TOOL: &str = "run_task";
const INVALID_PARAMS: i64 = -32602;
const PARSE_ERROR: i64 = -32700;

fn success(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn initialize_result() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": SERVER_NAME, "version": SERVER_VERSION}
    })
}

fn tools_list_result() -> Value {
    json!({"tools": [{
        "name": RUN_TASK_TOOL,
        "description": "Run a task with the Agentic agent and return its final answer",
        "inputSchema": {
            "type": "object",
            "properties": {"task": {"type": "string", "description": "What the agent should do"}},
            "required": ["task"]
        }
    }]})
}

fn tool_result(text: &str, is_error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

async fn call_tool(params: &Value, runner: &dyn TaskRunner) -> Result<Value, String> {
    if params["name"] != RUN_TASK_TOOL {
        return Err("unknown tool".into());
    }
    let task = params["arguments"]["task"]
        .as_str()
        .filter(|task| !task.trim().is_empty())
        .ok_or("task must be a non-empty string")?;
    Ok(match runner.run(task).await {
        Ok(text) => tool_result(&text, false),
        Err(message) => tool_result(&message, true),
    })
}

pub async fn handle_message(message: &Value, runner: &dyn TaskRunner) -> Option<Value> {
    let id = message.get("id")?;
    let method = message["method"].as_str().unwrap_or_default();
    Some(match method {
        "initialize" => success(id, initialize_result()),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, tools_list_result()),
        "tools/call" => match call_tool(&message["params"], runner).await {
            Ok(result) => success(id, result),
            Err(text) => failure(id, INVALID_PARAMS, &text),
        },
        _ => failure(id, METHOD_NOT_FOUND, "method not found"),
    })
}

pub async fn handle_line(line: &str, runner: &dyn TaskRunner) -> Option<Value> {
    match serde_json::from_str::<Value>(line) {
        Ok(message) => handle_message(&message, runner).await,
        Err(_) => Some(failure(&Value::Null, PARSE_ERROR, "parse error")),
    }
}

pub async fn serve_stdio(runner: &dyn TaskRunner) -> Result<(), String> {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        if line.trim().is_empty() {
            continue;
        }
        let Some(response) = handle_line(&line, runner).await else {
            continue;
        };
        let payload = format!("{response}\n");
        stdout
            .write_all(payload.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        stdout.flush().await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{EchoRunner, UnconfiguredRunner};

    async fn ask(message: Value) -> Option<Value> {
        handle_message(&message, &EchoRunner).await
    }

    #[tokio::test]
    async fn initialize_reports_tools_capability() {
        let reply = ask(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}))
            .await
            .unwrap();
        assert_eq!(reply["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }

    #[tokio::test]
    async fn lists_run_task_tool() {
        let reply = ask(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))
            .await
            .unwrap();
        assert_eq!(reply["result"]["tools"][0]["name"], RUN_TASK_TOOL);
    }

    #[tokio::test]
    async fn calls_run_task() {
        let reply = ask(json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": {"name": "run_task", "arguments": {"task": "x"}}}))
        .await
        .unwrap();
        assert_eq!(reply["result"]["content"][0]["text"], "done: x");
        assert_eq!(reply["result"]["isError"], false);
    }

    #[tokio::test]
    async fn bad_calls_and_failures() {
        let missing = ask(json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": {"name": "run_task", "arguments": {}}}))
        .await
        .unwrap();
        assert_eq!(missing["error"]["code"], INVALID_PARAMS);
        let failed = handle_message(
            &json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call",
                "params": {"name": "run_task", "arguments": {"task": "x"}}}),
            &UnconfiguredRunner,
        )
        .await
        .unwrap();
        assert_eq!(failed["result"]["isError"], true);
    }

    #[tokio::test]
    async fn notifications_get_no_reply_and_unknown_methods_error() {
        assert!(
            ask(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
                .await
                .is_none()
        );
        let unknown = ask(json!({"jsonrpc": "2.0", "id": 6, "method": "nope"}))
            .await
            .unwrap();
        assert_eq!(unknown["error"]["code"], METHOD_NOT_FOUND);
        let garbage = handle_line("not json", &EchoRunner).await.unwrap();
        assert_eq!(garbage["error"]["code"], PARSE_ERROR);
    }
}
