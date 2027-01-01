use std::collections::HashMap;

const OBSERVATION_PREFIX: &str = "obs#";

#[derive(Debug, Default, Clone)]
pub struct ObservationStore {
    next_id: usize,
    entries: HashMap<String, String>,
}

impl ObservationStore {
    pub fn clear(&mut self) {
        self.next_id = 0;
        self.entries.clear();
    }

    pub fn insert(&mut self, full_context: String) -> String {
        self.next_id += 1;
        let id = format!("{OBSERVATION_PREFIX}{}", self.next_id);
        self.entries.insert(id.clone(), full_context);
        id
    }

    pub fn get(&self, id: &str) -> Option<&str> {
        self.entries.get(id).map(String::as_str)
    }

    pub fn contents(&self) -> impl Iterator<Item = &str> {
        self.entries.values().map(String::as_str)
    }
}
