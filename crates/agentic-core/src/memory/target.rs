pub const USER_CHAR_BUDGET: usize = 2_000;
pub const MEMORY_CHAR_BUDGET: usize = 4_000;

const USER_TARGET: &str = "user";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTarget {
    User,
    Memory,
}

impl MemoryTarget {
    pub fn parse(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case(USER_TARGET) {
            Self::User
        } else {
            Self::Memory
        }
    }

    pub fn filename(self) -> &'static str {
        match self {
            Self::User => "USER.md",
            Self::Memory => "MEMORY.md",
        }
    }

    pub fn budget(self) -> usize {
        match self {
            Self::User => USER_CHAR_BUDGET,
            Self::Memory => MEMORY_CHAR_BUDGET,
        }
    }
}
