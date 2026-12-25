use std::io;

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
const INVALID_SITE: &str =
    "Nama situs tidak valid. Contoh: mail.google.com atau https://mail.google.com.";
const SAVE_FAILED: &str = "Daftar situs gagal disimpan.";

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
        Err(error) => {
            json!({"ok": false, "error": localize_account_error(&error), "sites": sites.sites()})
        }
    };
    emit(app, ACCOUNTS_EVENT, result);
    true
}

fn localize_account_error(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::InvalidInput => INVALID_SITE,
        _ => SAVE_FAILED,
    }
}
