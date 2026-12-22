use std::time::Duration;

use crate::ui_text::tr_render;

const TIRED_KEY: &str = "cli_agent_wait_tired";
const NERVOUS_KEY: &str = "cli_agent_wait_nervous";
const DONE_KEY: &str = "cli_agent_done";
const FAILED_KEY: &str = "cli_agent_failed";

struct WaitStage {
    after: Duration,
    key: &'static str,
    toast: bool,
}

const STAGES: [WaitStage; 3] = [
    WaitStage {
        after: Duration::from_secs(15),
        key: TIRED_KEY,
        toast: false,
    },
    WaitStage {
        after: Duration::from_secs(35),
        key: NERVOUS_KEY,
        toast: true,
    },
    WaitStage {
        after: Duration::from_secs(60),
        key: NERVOUS_KEY,
        toast: true,
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliNotice {
    pub line: String,
    pub toast: bool,
}

pub struct WaitNotifier {
    label: String,
    next_stage: usize,
}

impl WaitNotifier {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            next_stage: 0,
        }
    }

    pub fn notice_for(&mut self, idle: Duration) -> Option<CliNotice> {
        let stage = STAGES.get(self.next_stage)?;
        if idle < stage.after {
            return None;
        }
        self.next_stage += 1;
        let seconds = idle.as_secs().to_string();
        Some(CliNotice {
            line: tr_render(stage.key, &[("agent", &self.label), ("seconds", &seconds)]),
            toast: stage.toast,
        })
    }
}

pub fn done_notice(label: &str) -> CliNotice {
    CliNotice {
        line: tr_render(DONE_KEY, &[("agent", label)]),
        toast: true,
    }
}

pub fn failed_notice(label: &str, error: &str) -> CliNotice {
    CliNotice {
        line: tr_render(FAILED_KEY, &[("agent", label), ("error", error)]),
        toast: true,
    }
}
