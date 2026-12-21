use super::embeddings::{EmbeddingConfig, cosine, embed};
use super::store::MemoryStore;
use super::target::MemoryTarget;

pub const EMBEDDINGS_NOT_CONFIGURED: &str = "Semantic memory dedupe needs an embeddings API: set embed_base and embed_model in settings.json and store the key under \"embed\" in secrets.json.";
pub const DUPLICATE_SIMILARITY: f32 = 0.92;

pub async fn semantic_duplicate(
    http: &reqwest::Client,
    config: Option<&EmbeddingConfig>,
    entries: &[String],
    text: &str,
) -> Result<Option<String>, String> {
    let config = config.ok_or(EMBEDDINGS_NOT_CONFIGURED)?;
    if entries.is_empty() {
        return Ok(None);
    }
    let mut texts = entries.to_vec();
    texts.push(text.to_string());
    let vectors = embed(http, config, &texts).await?;
    let (candidate, existing) = vectors.split_last().ok_or(EMBEDDINGS_NOT_CONFIGURED)?;
    Ok(existing
        .iter()
        .zip(entries)
        .find(|(vector, _)| cosine(vector, candidate) >= DUPLICATE_SIMILARITY)
        .map(|(_, entry)| entry.clone()))
}

impl MemoryStore {
    pub async fn add_deduped(
        &self,
        http: &reqwest::Client,
        config: &EmbeddingConfig,
        target: MemoryTarget,
        text: &str,
    ) -> Result<String, String> {
        let entries = self.list(target);
        if entries
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(text.trim()))
        {
            return self.add(target, text);
        }
        match semantic_duplicate(http, Some(config), &entries, text).await {
            Ok(Some(existing)) => Ok(format!(
                "Already stored in {} (similar): {existing}",
                target.filename()
            )),
            Ok(None) => self.add(target, text),
            Err(error) => self
                .add(target, text)
                .map(|saved| format!("{saved} (semantic dedupe unavailable: {error})")),
        }
    }
}
