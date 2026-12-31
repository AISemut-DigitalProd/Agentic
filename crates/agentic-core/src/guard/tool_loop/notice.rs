use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopSignal {
    ExactFailureWarning,
    SameToolFailureWarning,
    NoProgressWarning,
    CycleWarning,
    ExactFailureBlock,
    NoProgressBlock,
    SameToolFailureHalt,
    CycleHalt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolLoopNotice {
    pub signal: LoopSignal,
    pub tool: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolLoopVerdict {
    Allow,
    Warn(ToolLoopNotice),
    Block(ToolLoopNotice),
    Halt(ToolLoopNotice),
}

impl LoopSignal {
    pub fn code(self) -> &'static str {
        match self {
            Self::ExactFailureWarning => "repeated_exact_failure_warning",
            Self::SameToolFailureWarning => "same_tool_failure_warning",
            Self::NoProgressWarning => "no_progress_warning",
            Self::CycleWarning => "alternating_call_cycle_warning",
            Self::ExactFailureBlock => "repeated_exact_failure_block",
            Self::NoProgressBlock => "no_progress_block",
            Self::SameToolFailureHalt => "same_tool_failure_halt",
            Self::CycleHalt => "alternating_call_cycle_halt",
        }
    }
}

impl ToolLoopNotice {
    pub fn new(signal: LoopSignal, tool: &str, count: u32) -> Self {
        Self {
            signal,
            tool: tool.to_string(),
            count,
        }
    }

    pub fn advice(&self) -> String {
        let Self { tool, count, .. } = self;
        match self.signal {
            LoopSignal::ExactFailureWarning => format!(
                "{tool} has failed {count} times with identical arguments. This looks like a loop; inspect the error and change strategy instead of retrying it unchanged."
            ),
            LoopSignal::SameToolFailureWarning => recovery_hint(tool, *count),
            LoopSignal::NoProgressWarning => format!(
                "{tool} returned the same result {count} times. Use the result already provided or change the arguments instead of repeating it unchanged."
            ),
            LoopSignal::CycleWarning => format!(
                "The calls [{tool}] have repeated in the same order {count} times with identical arguments and results. This looks like a loop; stop alternating and change approach: use what you already have, try different arguments or a different tool, or explain the blocker."
            ),
            LoopSignal::ExactFailureBlock => format!(
                "{tool} was not run again: the same call failed {count} times with identical arguments. Stop retrying it unchanged; change strategy or explain the blocker."
            ),
            LoopSignal::NoProgressBlock => format!(
                "{tool} was not run again: the same call returned the same result {count} times. Use the result already provided or try different arguments or a different tool."
            ),
            LoopSignal::CycleHalt => format!(
                "The calls [{tool}] repeated in the same order {count} times with identical results and no progress. The run is stopping so a person can choose a different approach; report honestly what was tried and what is still unresolved."
            ),
            LoopSignal::SameToolFailureHalt => format!(
                "{tool} failed {count} times in this run. Stop retrying the same failing tool path; the run is stopping so a person can choose a different approach."
            ),
        }
    }

    pub fn synthetic_result(&self) -> String {
        json!({
            "tool_loop_advice": self.advice(),
            "guardrail": {"code": self.signal.code(), "tool": self.tool, "count": self.count},
        })
        .to_string()
    }

    pub fn append_to(&self, result: &str, label: &str) -> String {
        format!(
            "{result}\n\n[{label}: {}; count={}; {}]",
            self.signal.code(),
            self.count,
            self.advice()
        )
    }
}

fn recovery_hint(tool: &str, count: u32) -> String {
    format!(
        "{tool} has failed {count} times this run. This looks like a loop. Keep using tools, but diagnose before retrying: inspect the latest error or output and verify your assumptions. Try different arguments, a narrower query or path, an absolute path when relevant, or a different tool that can make progress. If the blocker is external, report the blocker after one diagnostic attempt instead of repeating the same failing path."
    )
}
