#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DoneGates {
    pub verify: bool,
    pub denial: bool,
    pub failure: bool,
    pub promise: bool,
    pub promise_repeat: bool,
    pub brief: bool,
    pub numbers: bool,
    pub shrunk: bool,
    pub rejected_answer_chars: usize,
}
