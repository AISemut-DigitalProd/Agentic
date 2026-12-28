#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use agentic_core::watch::BrowserCheckPort;

use super::watch_fakes::FakeLight;

#[derive(Clone)]
pub struct FakeBrowser {
    pub text: String,
    pub calls: Arc<Mutex<Vec<String>>>,
}

impl FakeBrowser {
    pub fn returning(text: &str) -> Self {
        Self {
            text: text.to_string(),
            calls: Arc::default(),
        }
    }
}

impl BrowserCheckPort for FakeBrowser {
    fn read_target(&self, _url: &str, selector: &str) -> Result<String, String> {
        self.calls.lock().unwrap().push(selector.to_string());
        Ok(self.text.clone())
    }
}

pub fn set_page(light: &FakeLight, html: &str) {
    *light.body.lock().unwrap() = Ok(html.to_string());
}
