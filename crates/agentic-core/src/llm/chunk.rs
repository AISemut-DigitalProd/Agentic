#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chunk {
    Reasoning(String),
    Content(String),
}
