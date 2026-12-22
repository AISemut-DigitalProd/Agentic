use super::dispatcher::Dispatcher;
use super::port::{ApprovalPort, ScriptProcess, ToolHost};
use super::protocol::{RpcResponse, parse_request};

const MALFORMED_ID: u64 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptRun {
    pub output: String,
    pub calls: usize,
    pub error: Option<String>,
}

pub fn run_script_session<P, H, A>(
    process: &mut P,
    dispatcher: &mut Dispatcher<'_, H, A>,
    language: &str,
    source: &str,
) -> ScriptRun
where
    P: ScriptProcess,
    H: ToolHost,
    A: ApprovalPort,
{
    if let Err(error) = process.spawn(language, source) {
        return finished(String::new(), 0, Some(error));
    }
    let mut failure = None;
    while let Some(line) = process.recv_line() {
        let response = respond(dispatcher, &line);
        if let Err(error) = process.send_line(&response.encode()) {
            failure = Some(error);
            break;
        }
    }
    finished(process.finish(), dispatcher.calls(), failure)
}

fn respond<H: ToolHost, A: ApprovalPort>(
    dispatcher: &mut Dispatcher<'_, H, A>,
    line: &str,
) -> RpcResponse {
    let request = match parse_request(line) {
        Ok(request) => request,
        Err(reason) => return RpcResponse::failure(MALFORMED_ID, reason),
    };
    match dispatcher.dispatch(&request) {
        Ok(value) => RpcResponse::success(request.id, value),
        Err(error) => RpcResponse::failure(request.id, error.message()),
    }
}

fn finished(output: String, calls: usize, error: Option<String>) -> ScriptRun {
    ScriptRun {
        output,
        calls,
        error,
    }
}
