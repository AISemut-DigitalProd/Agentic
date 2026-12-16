use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::llm_bridge::LlmBridge;
use super::page_context::{page_context_message, page_fingerprint};
use super::ports::{BrowserPort, LlmPort, NO_ACTIVE_TAB};
use super::reply_slot::ReplySlot;

pub struct PageAwareLlm {
    inner: LlmBridge,
    browser: Arc<dyn BrowserPort>,
    context_js: &'static str,
    last_fingerprint: Arc<Mutex<String>>,
}

impl PageAwareLlm {
    pub fn new(inner: LlmBridge, browser: Arc<dyn BrowserPort>, context_js: &'static str) -> Self {
        Self {
            inner,
            browser,
            context_js,
            last_fingerprint: Arc::default(),
        }
    }

    pub fn last_fingerprint(&self) -> String {
        self.last_fingerprint
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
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
        self.inner.runtime().spawn(async move {
            let raw = match browser.eval(context_js).await {
                Ok(Value::String(raw)) => raw,
                _ => String::new(),
            };
            if let Some(fp) = page_fingerprint(&raw) {
                *fingerprint.lock().unwrap_or_else(PoisonError::into_inner) = fp;
            }
            let mut messages = messages;
            messages.push(page_context_message(&raw));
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
}
