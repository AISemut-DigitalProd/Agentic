#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use agentic_core::watch::{LightFetchPort, NotifierPort};

#[derive(Clone)]
pub struct FakeLight {
    pub body: Arc<Mutex<Result<String, String>>>,
    pub delay: Arc<Mutex<Duration>>,
}

impl FakeLight {
    pub fn page(html: &str) -> Self {
        Self {
            body: Arc::new(Mutex::new(Ok(html.to_string()))),
            delay: Arc::new(Mutex::new(Duration::ZERO)),
        }
    }

    pub fn set(&self, body: Result<String, String>) {
        *self.body.lock().unwrap() = body;
    }

    pub fn delay(&self, delay: Duration) {
        *self.delay.lock().unwrap() = delay;
    }
}

impl LightFetchPort for FakeLight {
    fn fetch(&self, _url: &str) -> Result<String, String> {
        std::thread::sleep(*self.delay.lock().unwrap());
        self.body.lock().unwrap().clone()
    }
}

#[derive(Clone, Default)]
pub struct FakeNotifier {
    pub sent: Arc<Mutex<Vec<(String, String)>>>,
}

impl NotifierPort for FakeNotifier {
    fn notify(&self, title: &str, body: &str) {
        self.sent
            .lock()
            .unwrap()
            .push((title.to_string(), body.to_string()));
    }
}
