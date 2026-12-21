pub struct InterruptContext {
    pub hidden: bool,
    pub sleeping: bool,
    pub focus_until: Option<u64>,
    pub now_secs: u64,
    pub agent_coding: bool,
}

pub fn should_interrupt(context: &InterruptContext) -> bool {
    !(context.hidden
        || context.sleeping
        || context.agent_coding
        || focus_active(context.focus_until, context.now_secs))
}

fn focus_active(focus_until: Option<u64>, now_secs: u64) -> bool {
    focus_until.is_some_and(|until| now_secs < until)
}
