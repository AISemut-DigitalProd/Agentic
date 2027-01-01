#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DoneGates {
    pub verify: bool,
    pub denial: bool,
    pub failure: bool,
    pub promise: bool,
    pub brief: bool,
}
