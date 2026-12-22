use std::collections::VecDeque;

pub const MIN_GAP_MS: u64 = 3_000;
pub const RECENT_WINDOW: usize = 5;
pub const MAX_SPOKEN_CHARS: usize = 120;
const OPENER: &str = "Sekarang saya";
const DEFAULT_VERB: &str = "mengerjakan";

const VERB_TABLE: [(&str, &str); 8] = [
    ("open", "membuka"),
    ("click", "mengklik"),
    ("type", "mengetik"),
    ("scroll", "menggulir"),
    ("search", "mencari"),
    ("close", "menutup"),
    ("buka", "membuka"),
    ("cari", "mencari"),
];

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

pub fn spoken_sentence(description: &str) -> Option<String> {
    let cleaned = description.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return None;
    }
    let (first, rest) = cleaned.split_once(' ').unwrap_or((cleaned.as_str(), ""));
    let key = first.to_lowercase();
    let (verb, object) = match VERB_TABLE.iter().find(|(word, _)| *word == key) {
        Some((_, spoken)) => (*spoken, rest),
        None => (DEFAULT_VERB, cleaned.as_str()),
    };
    let sentence = format!("{OPENER} {verb} {object}");
    Some(sentence.trim().chars().take(MAX_SPOKEN_CHARS).collect())
}

pub struct Narrator<C: Clock> {
    clock: C,
    last_spoken_ms: Option<u64>,
    recent: VecDeque<String>,
}

impl<C: Clock> Narrator<C> {
    pub fn new(clock: C) -> Self {
        Self {
            clock,
            last_spoken_ms: None,
            recent: VecDeque::new(),
        }
    }

    pub fn narrate(&mut self, description: &str) -> Option<String> {
        let sentence = spoken_sentence(description)?;
        if self.recent.contains(&sentence) || self.is_rate_limited() {
            return None;
        }
        self.last_spoken_ms = Some(self.clock.now_ms());
        self.recent.push_back(sentence.clone());
        if self.recent.len() > RECENT_WINDOW {
            self.recent.pop_front();
        }
        Some(sentence)
    }

    fn is_rate_limited(&self) -> bool {
        self.last_spoken_ms
            .is_some_and(|last| self.clock.now_ms().saturating_sub(last) < MIN_GAP_MS)
    }
}
