use std::path::Path;

use serde_json::{Value, json};

use super::parse::parse_updates;
use super::payload::{
    answer_callback_payload, get_file_payload, get_updates_payload, send_buttons_payload,
    send_photo_payload, send_text_payload,
};
use crate::gateway::error::GatewayError;
use crate::gateway::platform::MessagePlatform;
use crate::gateway::types::{Button, ChatId, Photo, Update, VoiceMemo};

const SEND_MESSAGE: &str = "sendMessage";
const SEND_PHOTO: &str = "sendPhoto";
const GET_UPDATES: &str = "getUpdates";
const GET_FILE: &str = "getFile";
const GET_ME: &str = "getMe";
const ANSWER_CALLBACK: &str = "answerCallbackQuery";
const PHOTO_FIELD: &str = "photo";
const MISSING_FILE_PATH: &str = "Telegram getFile response has no file_path";
const MISSING_USERNAME: &str = "Telegram getMe response has no username";
const UPLOAD_UNSUPPORTED: &str = "This transport cannot upload files";

pub trait HttpTransport: Send + Sync {
    fn post_json(&self, method: &str, body: &Value) -> Result<Value, String>;
    fn download(&self, remote_path: &str) -> Result<String, String>;

    fn post_file(
        &self,
        _method: &str,
        _fields: &[(&str, String)],
        _field: &str,
        _path: &Path,
    ) -> Result<Value, String> {
        Err(UPLOAD_UNSUPPORTED.into())
    }
}

pub struct TelegramPlatform<T: HttpTransport> {
    transport: T,
}

impl<T: HttpTransport> TelegramPlatform<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn bot_username(&self) -> Result<String, GatewayError> {
        let response = self.request(GET_ME, &json!({}))?;
        response["result"]["username"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| GatewayError(MISSING_USERNAME.into()))
    }

    fn upload_photo(&self, chat: ChatId, photo: &Photo) -> Result<(), GatewayError> {
        let fields = [
            ("chat_id", chat.0.to_string()),
            ("caption", photo.caption.clone()),
        ];
        self.transport
            .post_file(SEND_PHOTO, &fields, PHOTO_FIELD, Path::new(&photo.source))
            .map(drop)
            .map_err(GatewayError)
    }

    fn call(&self, method: &str, body: &Value) -> Result<(), GatewayError> {
        self.request(method, body).map(drop)
    }

    fn request(&self, method: &str, body: &Value) -> Result<Value, GatewayError> {
        self.transport.post_json(method, body).map_err(GatewayError)
    }
}

impl<T: HttpTransport> MessagePlatform for TelegramPlatform<T> {
    fn send_text(&self, chat: ChatId, text: &str) -> Result<(), GatewayError> {
        self.call(SEND_MESSAGE, &send_text_payload(chat, text))
    }

    fn send_photo(&self, chat: ChatId, photo: &Photo) -> Result<(), GatewayError> {
        if Path::new(&photo.source).is_file() {
            return self.upload_photo(chat, photo);
        }
        self.call(SEND_PHOTO, &send_photo_payload(chat, photo))
    }

    fn send_buttons(
        &self,
        chat: ChatId,
        text: &str,
        buttons: &[Button],
    ) -> Result<(), GatewayError> {
        self.call(SEND_MESSAGE, &send_buttons_payload(chat, text, buttons))
    }

    fn poll_updates(&self, offset: Option<i64>) -> Result<Vec<Update>, GatewayError> {
        let response = self.request(GET_UPDATES, &get_updates_payload(offset))?;
        Ok(parse_updates(&response))
    }

    fn fetch_voice(&self, voice: &VoiceMemo) -> Result<String, GatewayError> {
        let response = self.request(GET_FILE, &get_file_payload(&voice.file_id))?;
        let remote_path = response["result"]["file_path"]
            .as_str()
            .ok_or_else(|| GatewayError(MISSING_FILE_PATH.into()))?;
        self.transport.download(remote_path).map_err(GatewayError)
    }

    fn answer_callback(&self, callback_id: &str) -> Result<(), GatewayError> {
        self.call(ANSWER_CALLBACK, &answer_callback_payload(callback_id))
    }
}
