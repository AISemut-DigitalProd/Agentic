use agentic_core::approval::AccountSites;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const LIST_OP: &str = "accountsList";
const ADD_OP: &str = "accountsAdd";
const REMOVE_OP: &str = "accountsRemove";
const ACCOUNTS_EVENT: &str = "accounts";
const SITE_KEY: &str = "site";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let sites = AccountSites::at(app.state::<AppState>().paths.accounts_file());
    let site = payload[SITE_KEY].as_str().unwrap_or_default();
    let outcome = match op {
        LIST_OP => Ok(()),
        ADD_OP => sites.add(site),
        REMOVE_OP => sites.remove(site),
        _ => return false,
    };
    let result = match outcome {
        Ok(()) => json!({"ok": true, "sites": sites.sites()}),
        Err(error) => json!({"ok": false, "error": error.to_string(), "sites": sites.sites()}),
    };
    emit(app, ACCOUNTS_EVENT, result);
    true
}
