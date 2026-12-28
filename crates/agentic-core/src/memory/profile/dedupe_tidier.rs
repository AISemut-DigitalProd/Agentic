use super::tidy::ProfileTidier;

const LISTED_PREFIX: &str = "- ";

#[derive(Debug, Clone, Copy)]
pub struct DedupeTidier {
    pub max_chars: usize,
}

impl ProfileTidier for DedupeTidier {
    fn tidy(&self, prompt: &str) -> Result<Vec<String>, String> {
        let mut kept: Vec<String> = Vec::new();
        for entry in prompt.lines().filter_map(|l| l.strip_prefix(LISTED_PREFIX)) {
            let entry = entry.trim();
            let duplicate = kept.iter().any(|seen| seen.eq_ignore_ascii_case(entry));
            if !entry.is_empty() && !duplicate {
                kept.push(entry.to_string());
            }
        }
        while total_chars(&kept) > self.max_chars && kept.len() > 1 {
            kept.remove(0);
        }
        Ok(kept)
    }
}

fn total_chars(entries: &[String]) -> usize {
    entries.iter().map(|entry| entry.chars().count()).sum()
}
