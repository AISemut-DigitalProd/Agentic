#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChatId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub source: String,
    pub caption: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingMessage {
    pub chat: ChatId,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceMemo {
    pub chat: ChatId,
    pub file_id: String,
    pub duration_secs: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonCallback {
    pub chat: ChatId,
    pub callback_id: String,
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateKind {
    Message(IncomingMessage),
    Voice(VoiceMemo),
    Callback(ButtonCallback),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub id: i64,
    pub kind: UpdateKind,
}

impl Update {
    pub fn chat(&self) -> ChatId {
        match &self.kind {
            UpdateKind::Message(message) => message.chat,
            UpdateKind::Voice(voice) => voice.chat,
            UpdateKind::Callback(callback) => callback.chat,
        }
    }
}
