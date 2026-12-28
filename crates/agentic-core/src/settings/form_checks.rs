use super::agent_settings::DEFAULT_PYTHON_MODE;
use super::form::SANDBOX_MODES;
use crate::ui_text::{EMBED_PAIR_ERROR, EMBED_URL_SCHEME_ERROR};

const LEGACY_LOCAL_MODE: &str = "local";
const LEGACY_LOCAL_TARGET: &str = "bwrap";
const ALLOWED_SCHEMES: [&str; 2] = ["http://", "https://"];

pub(super) fn validate_embeddings(base: &str, model: &str) -> Result<(), &'static str> {
    if base.is_empty() != model.is_empty() {
        return Err(EMBED_PAIR_ERROR);
    }
    if !base.is_empty() && !has_allowed_scheme(base) {
        return Err(EMBED_URL_SCHEME_ERROR);
    }
    Ok(())
}

pub(super) fn view_sandbox_mode(stored: &str) -> &str {
    let mode = stored.trim();
    if mode == LEGACY_LOCAL_MODE {
        return LEGACY_LOCAL_TARGET;
    }
    SANDBOX_MODES
        .into_iter()
        .find(|known| *known == mode)
        .unwrap_or(DEFAULT_PYTHON_MODE)
}

pub(super) fn has_allowed_scheme(url: &str) -> bool {
    ALLOWED_SCHEMES.iter().any(|scheme| url.starts_with(scheme))
}
