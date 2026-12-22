pub const PYTHON_PROGRAM: &str = "python3";
pub const PYTHON_FLAGS: [&str; 3] = ["-I", "-B", "-u"];
pub const SHELL_PROGRAM: &str = "sh";
pub const INLINE_FLAG: &str = "-c";

const PYTHON_PRELUDE: &str = r#"import json
import sys

_rpc_out = sys.stdout
_rpc_in = sys.stdin
sys.stdout = sys.stderr
_rpc_counter = 0


def tool(name, **args):
    global _rpc_counter
    _rpc_counter += 1
    request = {"id": _rpc_counter, "tool": name, "args": args}
    _rpc_out.write(json.dumps(request) + "\n")
    _rpc_out.flush()
    reply = json.loads(_rpc_in.readline())
    if "error" in reply:
        raise RuntimeError(reply["error"])
    return reply.get("ok")


"#;

const SHELL_PRELUDE: &str = "exec 3>&1 1>&2\n";

pub fn python_program(source: &str) -> String {
    format!("{PYTHON_PRELUDE}{source}")
}

pub fn shell_program(source: &str) -> String {
    format!("{SHELL_PRELUDE}{source}")
}
