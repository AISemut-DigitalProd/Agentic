use std::path::PathBuf;

use super::task_set::DEFAULT_TASKS_PATH;

pub const EVAL_USAGE: &str = "usage: agentic eval [--tasks <path>] [--filter <text>] [--timeout-secs <n>] [--model <label>] [--out-dir <dir>]";
pub const DEFAULT_OUT_DIR: &str = "docs/evidence";

const TASKS_FLAG: &str = "--tasks";
const FILTER_FLAG: &str = "--filter";
const TIMEOUT_FLAG: &str = "--timeout-secs";
const MODEL_FLAG: &str = "--model";
const OUT_DIR_FLAG: &str = "--out-dir";

#[derive(Debug, PartialEq)]
pub struct EvalRequest {
    pub tasks: PathBuf,
    pub filter: Option<String>,
    pub timeout_secs: Option<u64>,
    pub model: Option<String>,
    pub out_dir: PathBuf,
}

impl Default for EvalRequest {
    fn default() -> Self {
        Self {
            tasks: PathBuf::from(DEFAULT_TASKS_PATH),
            filter: None,
            timeout_secs: None,
            model: None,
            out_dir: PathBuf::from(DEFAULT_OUT_DIR),
        }
    }
}

pub fn parse_eval(rest: &[String]) -> Result<EvalRequest, String> {
    let mut request = EvalRequest::default();
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        let value = iter.next().ok_or_else(|| EVAL_USAGE.to_string())?;
        match flag.as_str() {
            TASKS_FLAG => request.tasks = PathBuf::from(value),
            FILTER_FLAG => request.filter = Some(value.clone()),
            MODEL_FLAG => request.model = Some(value.clone()),
            OUT_DIR_FLAG => request.out_dir = PathBuf::from(value),
            TIMEOUT_FLAG => {
                request.timeout_secs = Some(
                    value
                        .parse()
                        .ok()
                        .filter(|seconds| *seconds > 0)
                        .ok_or_else(|| format!("bad timeout: {value}"))?,
                );
            }
            _ => return Err(EVAL_USAGE.to_string()),
        }
    }
    Ok(request)
}
