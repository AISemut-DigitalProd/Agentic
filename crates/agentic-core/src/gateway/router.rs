use std::sync::Arc;

use super::allowlist::ChatAllowlist;
use super::approval::{ApprovalResolver, parse_decision};
use super::error::GatewayError;
use super::platform::MessagePlatform;
use super::types::{ButtonCallback, IncomingMessage, Update, UpdateKind, VoiceMemo};
use crate::external::AudioTranscriber;

pub const APPROVED_REPLY: &str = "Disetujui.";
pub const DENIED_REPLY: &str = "Ditolak.";
pub const STALE_REPLY: &str = "Permintaan ini sudah tidak berlaku.";
pub const VOICE_FAILED_REPLY: &str = "Pesan suara tidak bisa ditranskripsi.";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct PollBatch {
    pub messages: Vec<IncomingMessage>,
    pub next_offset: Option<i64>,
}

pub struct Gateway<P: MessagePlatform> {
    platform: P,
    allowlist: ChatAllowlist,
    transcriber: Arc<dyn AudioTranscriber>,
    resolver: Arc<dyn ApprovalResolver>,
}

impl<P: MessagePlatform> Gateway<P> {
    pub fn new(
        platform: P,
        allowlist: ChatAllowlist,
        transcriber: Arc<dyn AudioTranscriber>,
        resolver: Arc<dyn ApprovalResolver>,
    ) -> Self {
        Self {
            platform,
            allowlist,
            transcriber,
            resolver,
        }
    }

    pub fn platform(&self) -> &P {
        &self.platform
    }

    pub fn poll_once(&self, offset: Option<i64>) -> Result<PollBatch, GatewayError> {
        let updates = self.platform.poll_updates(offset)?;
        let next_offset = updates.iter().map(|update| update.id + 1).max().or(offset);
        let messages = updates
            .into_iter()
            .filter_map(|update| self.handle(update))
            .collect();
        Ok(PollBatch {
            messages,
            next_offset,
        })
    }

    pub fn handle(&self, update: Update) -> Option<IncomingMessage> {
        if !self.allowlist.allows(update.chat()) {
            return None;
        }
        match update.kind {
            UpdateKind::Message(message) => Some(message),
            UpdateKind::Voice(voice) => self.transcribe_voice(&voice),
            UpdateKind::Callback(callback) => {
                self.resolve_callback(&callback);
                None
            }
        }
    }

    fn transcribe_voice(&self, voice: &VoiceMemo) -> Option<IncomingMessage> {
        let transcript = self
            .platform
            .fetch_voice(voice)
            .map_err(|error| error.0)
            .and_then(|path| self.transcriber.transcribe(&path));
        match transcript {
            Ok(text) => Some(IncomingMessage {
                chat: voice.chat,
                text,
            }),
            Err(_) => {
                self.platform.send_text(voice.chat, VOICE_FAILED_REPLY).ok();
                None
            }
        }
    }

    fn resolve_callback(&self, callback: &ButtonCallback) {
        self.platform.answer_callback(&callback.callback_id).ok();
        let Some((request_id, approve)) = parse_decision(&callback.data) else {
            return;
        };
        let reply = match (
            self.resolver.resolve(callback.chat, request_id, approve),
            approve,
        ) {
            (false, _) => STALE_REPLY,
            (true, true) => APPROVED_REPLY,
            (true, false) => DENIED_REPLY,
        };
        self.platform.send_text(callback.chat, reply).ok();
    }
}
