use super::control::DesktopControl;

const UNSUPPORTED_INPUT: &str =
    "Desktop pointer and keyboard control is not yet available on this operating system.";

impl DesktopControl {
    pub async fn move_to(&self, _x: f64, _y: f64) -> Result<(), String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }

    pub async fn click(&self, _x: f64, _y: f64, _double: bool) -> Result<(), String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }

    pub async fn type_text(&self, _text: &str) -> Result<(), String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }

    pub async fn paste_text(&self, _text: &str, _restore: bool) -> Result<bool, String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }

    pub async fn key(&self, _keysym: i32, _mods: &[String]) -> Result<(), String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }

    pub async fn scroll(&self, _dy: i32) -> Result<(), String> {
        Err(UNSUPPORTED_INPUT.to_string())
    }
}
