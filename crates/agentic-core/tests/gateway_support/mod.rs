#![allow(dead_code, unused_imports)]

mod driver;

pub use driver::FakeDriver;

use std::sync::Mutex;

use agentic_core::external::AudioTranscriber;
use agentic_core::gateway::{
    Button, ChatId, GatewayError, MessagePlatform, Photo, Update, VoiceMemo,
};

pub const ALLOWED_CHAT: i64 = 1001;
pub const VOICE_PATH: &str = "/tmp/voice.ogg";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    Text(i64, String),
    Photo(i64, Photo),
    Buttons(i64, String, Vec<Button>),
    Answered(String),
}

#[derive(Default)]
pub struct FakePlatform {
    pub sent: Mutex<Vec<Sent>>,
    pub updates: Mutex<Vec<Update>>,
}

impl FakePlatform {
    pub fn sent(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }

    fn record(&self, entry: Sent) -> Result<(), GatewayError> {
        self.sent.lock().unwrap().push(entry);
        Ok(())
    }
}

impl MessagePlatform for FakePlatform {
    fn send_text(&self, chat: ChatId, text: &str) -> Result<(), GatewayError> {
        self.record(Sent::Text(chat.0, text.into()))
    }

    fn send_photo(&self, chat: ChatId, photo: &Photo) -> Result<(), GatewayError> {
        self.record(Sent::Photo(chat.0, photo.clone()))
    }

    fn send_buttons(
        &self,
        chat: ChatId,
        text: &str,
        buttons: &[Button],
    ) -> Result<(), GatewayError> {
        self.record(Sent::Buttons(chat.0, text.into(), buttons.to_vec()))
    }

    fn poll_updates(&self, _offset: Option<i64>) -> Result<Vec<Update>, GatewayError> {
        Ok(std::mem::take(&mut *self.updates.lock().unwrap()))
    }

    fn fetch_voice(&self, _voice: &VoiceMemo) -> Result<String, GatewayError> {
        Ok(VOICE_PATH.into())
    }

    fn answer_callback(&self, callback_id: &str) -> Result<(), GatewayError> {
        self.record(Sent::Answered(callback_id.into()))
    }
}

pub struct FakeTranscriber(pub Result<String, String>);

impl AudioTranscriber for FakeTranscriber {
    fn transcribe(&self, _source: &str) -> Result<String, String> {
        self.0.clone()
    }
}
