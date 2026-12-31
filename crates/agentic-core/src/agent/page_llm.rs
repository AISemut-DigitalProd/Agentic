use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::llm_bridge::LlmBridge;
use super::page_context::{
    is_blank_page, page_context_message, page_fingerprint, site_note_message,
};
use super::ports::{BrowserPort, LlmPort, NO_ACTIVE_TAB};
use super::reply_slot::ReplySlot;
use super::screen_state::ScreenState;
use crate::context_files::SiteNotes;
use crate::llm::{MixtureStage, ModelHints};
use crate::safety::injection_log;

pub type InjectionAlert = Arc<dyn Fn(&str) + Send + Sync>;

pub struct PageAwareLlm {
    inner: LlmBridge,
    browser: Arc<dyn BrowserPort>,
    context_js: &'static str,
    last_fingerprint: Arc<Mutex<String>>,
    alert: Option<InjectionAlert>,
    screen: Arc<Mutex<ScreenState>>,
    site_notes: Option<SiteNotes>,
}

impl PageAwareLlm {
    pub fn new(inner: LlmBridge, browser: Arc<dyn BrowserPort>, context_js: &'static str) -> Self {
        Self {
            inner,
            browser,
            context_js,
            last_fingerprint: Arc::default(),
            alert: None,
            screen: Arc::default(),
            site_notes: None,
        }
    }

    pub fn with_injection_alert(mut self, alert: InjectionAlert) -> Self {
        self.alert = Some(alert);
        self
    }

    pub fn with_site_notes(mut self, notes: SiteNotes) -> Self {
        self.site_notes = Some(notes);
        self
    }

    pub fn bridge(&self) -> &LlmBridge {
        &self.inner
    }
}

impl LlmPort for PageAwareLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        let bridge = self.inner.clone();
        let browser = Arc::clone(&self.browser);
        let context_js = self.context_js;
        let fingerprint = Arc::clone(&self.last_fingerprint);
        let alert = self.alert.clone();
        let screen = Arc::clone(&self.screen);
        let site_notes = self.site_notes.clone();
        self.inner.runtime().spawn(async move {
            let raw = match browser.eval(context_js).await {
                Ok(Value::String(raw)) => raw,
                _ => String::new(),
            };
            if let Some(fp) = page_fingerprint(&raw) {
                *fingerprint.lock().unwrap_or_else(PoisonError::into_inner) = fp;
            }
            let mut messages = messages;
            if is_blank_page(&raw) {
                bridge.run(messages, sink).await;
                return;
            }
            let (context, signals) = page_context_message(&raw);
            if let Some(alert) = alert.filter(|_| !signals.is_empty()) {
                alert(&injection_log(&signals));
            }
            messages.push(context);
            let note = site_notes
                .as_ref()
                .and_then(|notes| site_note_message(notes, &raw));
            messages.extend(note);
            let screen_messages = screen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .ingest(&raw);
            messages.extend(screen_messages);
            bridge.run(messages, sink).await;
        });
    }

    fn ready(&self) -> Result<(), String> {
        if self.browser.has_active_page() {
            Ok(())
        } else {
            Err(NO_ACTIVE_TAB.to_string())
        }
    }

    fn begin_step(&self, step: u32) {
        self.inner.begin_step(step);
    }

    fn cancel_in_flight(&self) {
        self.inner.cancel_in_flight();
    }

    fn set_model_hints(&self, hints: ModelHints) {
        self.inner.set_model_hints(hints);
    }

    fn has_fallback(&self, skip: &[String]) -> bool {
        self.inner.has_fallback(skip)
    }

    fn rotates_models(&self) -> bool {
        self.inner.rotates_models()
    }

    fn set_loaded_tools(&self, names: HashSet<String>) {
        self.inner.set_loaded_tools(names);
    }

    fn set_plan_mode(&self, enabled: bool) {
        self.inner.set_plan_mode(enabled);
    }

    fn mixture(&self, stage: MixtureStage, messages: Vec<Value>, sink: ReplySlot) -> bool {
        self.inner.mixture(stage, messages, sink)
    }

    fn ask_side(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        self.inner.ask_side(messages, sink)
    }

    fn page_fingerprint(&self) -> String {
        self.last_fingerprint
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn screen_change(&self) -> String {
        self.screen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .change()
            .to_string()
    }

    fn reject_mark(&self, action: &Value) -> Option<String> {
        self.screen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .reject(action)
    }
}
