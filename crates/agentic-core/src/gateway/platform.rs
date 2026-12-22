use super::error::GatewayError;
use super::types::{Button, ChatId, Photo, Update, VoiceMemo};

pub trait MessagePlatform: Send + Sync {
    fn send_text(&self, chat: ChatId, text: &str) -> Result<(), GatewayError>;
    fn send_photo(&self, chat: ChatId, photo: &Photo) -> Result<(), GatewayError>;
    fn send_buttons(
        &self,
        chat: ChatId,
        text: &str,
        buttons: &[Button],
    ) -> Result<(), GatewayError>;
    fn poll_updates(&self, offset: Option<i64>) -> Result<Vec<Update>, GatewayError>;
    fn fetch_voice(&self, voice: &VoiceMemo) -> Result<String, GatewayError>;
    fn answer_callback(&self, callback_id: &str) -> Result<(), GatewayError>;
}
