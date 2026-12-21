use serde_json::Value;

use super::read_only::is_read_only;
use super::scope_path::ScopePath;
use crate::llm::ToolCall;

pub const READ_FILE: &str = "read_file";
pub const LIST_DIR: &str = "list_dir";
pub const SEARCH_FILES: &str = "search_files";
pub const PATH_SCOPED_READERS: [&str; 3] = [READ_FILE, LIST_DIR, SEARCH_FILES];
const PATH_KEY: &str = "path";
const WORKSPACE_ROOT: &str = ".";
const MIN_PARALLEL_RUN: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchSegment {
    Parallel(usize),
    Sequential(usize),
}

pub fn should_parallelize_batch(calls: &[ToolCall]) -> bool {
    calls.len() >= MIN_PARALLEL_RUN && plan_batch(calls) == [BatchSegment::Parallel(calls.len())]
}

pub fn plan_batch(calls: &[ToolCall]) -> Vec<BatchSegment> {
    let mut planner = Planner::default();
    for call in calls {
        match parallel_scope(&call.name, &call.arguments) {
            Some(scope) => planner.admit(scope),
            None => planner.barrier(),
        }
    }
    planner.finish()
}

fn parallel_scope(name: &str, arguments: &Value) -> Option<ScopePath> {
    if !is_read_only(name) || !PATH_SCOPED_READERS.contains(&name) {
        return None;
    }
    let arguments = arguments.as_object()?;
    let raw = match arguments.get(PATH_KEY) {
        Some(path) => path.as_str()?,
        None if name == READ_FILE => return None,
        None => WORKSPACE_ROOT,
    };
    ScopePath::normalize(raw)
}

#[derive(Default)]
struct Planner {
    segments: Vec<BatchSegment>,
    run: Vec<ScopePath>,
}

impl Planner {
    fn admit(&mut self, scope: ScopePath) {
        if self.run.iter().any(|reserved| reserved.overlaps(&scope)) {
            self.close_run();
        }
        self.run.push(scope);
    }

    fn barrier(&mut self) {
        self.close_run();
        self.extend_sequential(1);
    }

    fn finish(mut self) -> Vec<BatchSegment> {
        self.close_run();
        self.segments
    }

    fn close_run(&mut self) {
        let count = self.run.len();
        self.run.clear();
        if count >= MIN_PARALLEL_RUN {
            self.segments.push(BatchSegment::Parallel(count));
        } else if count > 0 {
            self.extend_sequential(count);
        }
    }

    fn extend_sequential(&mut self, count: usize) {
        if let Some(BatchSegment::Sequential(existing)) = self.segments.last_mut() {
            *existing += count;
            return;
        }
        self.segments.push(BatchSegment::Sequential(count));
    }
}
