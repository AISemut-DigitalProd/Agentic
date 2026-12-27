use crate::ui_text::Entry;
use crate::ui_text::*;

pub const ENTRIES: &[Entry] = &[
    ("doctor_browser_label", DOCTOR_BROWSER_LABEL),
    ("doctor_browser_connected", DOCTOR_BROWSER_CONNECTED),
    ("doctor_browser_disconnected", DOCTOR_BROWSER_DISCONNECTED),
    ("doctor_keys_label", DOCTOR_KEYS_LABEL),
    ("doctor_no_keys", DOCTOR_NO_KEYS),
    ("doctor_keys_responded", DOCTOR_KEYS_RESPONDED),
    ("doctor_key_rejected", DOCTOR_KEY_REJECTED),
    ("doctor_key_failed", DOCTOR_KEY_FAILED),
    ("doctor_not_on_path", DOCTOR_NOT_ON_PATH),
    ("doctor_fix_whisper", DOCTOR_FIX_WHISPER),
    ("doctor_fix_tesseract", DOCTOR_FIX_TESSERACT),
    ("doctor_fix_bubblewrap", DOCTOR_FIX_BUBBLEWRAP),
    ("doctor_fix_ollama", DOCTOR_FIX_OLLAMA),
    ("doctor_fix_api_key", DOCTOR_FIX_API_KEY),
    ("doctor_fix_browser", DOCTOR_FIX_BROWSER),
];
