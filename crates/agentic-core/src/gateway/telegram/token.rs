use crate::settings::Secrets;

pub const TELEGRAM_TOKEN_KEY: &str = "telegram_bot_token";

pub fn bot_token(secrets: &Secrets) -> Option<String> {
    secrets.get(TELEGRAM_TOKEN_KEY).map(str::to_string)
}
