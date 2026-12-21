use std::path::{Component, Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopePath {
    absolute: bool,
    parts: Vec<String>,
}

impl ScopePath {
    pub fn normalize(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut scope = Self {
            absolute: false,
            parts: Vec::new(),
        };
        for component in Path::new(trimmed).components() {
            match component {
                Component::Normal(segment) => scope.parts.push(segment.to_str()?.to_string()),
                Component::CurDir => continue,
                Component::RootDir | Component::Prefix(_) => scope.absolute = true,
                Component::ParentDir => return None,
            }
        }
        Some(scope)
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        if self.absolute != other.absolute {
            return true;
        }
        let shared = self.parts.len().min(other.parts.len());
        self.parts[..shared] == other.parts[..shared]
    }
}
