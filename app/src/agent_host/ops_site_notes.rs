use agentic_core::context_files::SiteNotes;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "siteNotesList";
const SAVE_OP: &str = "siteNotesSave";
const DELETE_OP: &str = "siteNotesDelete";
const NOTES_EVENT: &str = "siteNotes";
const HOST_KEY: &str = "host";
const TEXT_KEY: &str = "text";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let notes = SiteNotes::new(app.state::<AppState>().paths.site_notes_dir());
    let host = payload[HOST_KEY].as_str().unwrap_or_default();
    let outcome = match op {
        LIST_OP => Ok(()),
        SAVE_OP => notes
            .save(host, payload[TEXT_KEY].as_str().unwrap_or_default())
            .map(|_| ()),
        DELETE_OP => notes.delete(host),
        _ => return false,
    };
    emit(app, NOTES_EVENT, listing(&notes, outcome));
    true
}

fn listing(notes: &SiteNotes, outcome: std::io::Result<()>) -> Value {
    let entries: Vec<Value> = notes
        .list()
        .into_iter()
        .map(|note| json!({"host": note.host, "text": note.text}))
        .collect();
    match outcome {
        Ok(()) => json!({"ok": true, "notes": entries}),
        Err(error) => json!({"ok": false, "error": error.to_string(), "notes": entries}),
    }
}
