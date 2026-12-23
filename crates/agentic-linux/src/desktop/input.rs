use std::time::Duration;

use ashpd::desktop::remote_desktop::{Axis, KeyState};

use super::clipboard::{read_clipboard, write_clipboard};
use super::control::DesktopControl;
use super::keys::{char_keysym, modifier_keysyms};
use super::session::portal_error;

const LEFT_BUTTON: i32 = 0x110;
const PRESS_GAP: Duration = Duration::from_millis(40);
const DOUBLE_CLICK_GAP: Duration = Duration::from_millis(60);
const KEY_GAP: Duration = Duration::from_millis(18);
const PASTE_SETTLE: Duration = Duration::from_millis(180);
const PASTE_KEY: char = 'v';
const PASTE_MODIFIER: &str = "ctrl";
const SESSION_ENDED: &str =
    "The GNOME remote desktop session ended; the next desktop action will reconnect.";

impl DesktopControl {
    pub async fn move_to(&self, x: f64, y: f64) -> Result<(), String> {
        let result = self.pointer_to(x, y).await;
        self.settle(result).await
    }

    pub async fn click(&self, x: f64, y: f64, double: bool) -> Result<(), String> {
        let result = self.click_at(x, y, double).await;
        self.settle(result).await
    }

    pub async fn type_text(&self, text: &str) -> Result<(), String> {
        let mut result = Ok(());
        for character in text.chars() {
            result = self.tap(char_keysym(character), &[]).await;
            if result.is_err() {
                break;
            }
        }
        self.settle(result).await
    }

    pub async fn paste_text(&self, text: &str, restore: bool) -> Result<bool, String> {
        let previous = if restore {
            read_clipboard().await.unwrap_or_default()
        } else {
            None
        };
        if write_clipboard(text).await.is_err() {
            self.type_text(text).await?;
            return Ok(false);
        }
        let modifiers = modifier_keysyms(&[PASTE_MODIFIER.to_string()]);
        let result = self.tap(char_keysym(PASTE_KEY), &modifiers).await;
        tokio::time::sleep(PASTE_SETTLE).await;
        if restore {
            write_clipboard(previous.as_deref().unwrap_or_default())
                .await
                .ok();
        }
        self.settle(result).await.map(|()| true)
    }

    pub async fn key(&self, keysym: i32, mods: &[String]) -> Result<(), String> {
        let result = self.tap(keysym, &modifier_keysyms(mods)).await;
        self.settle(result).await
    }

    pub async fn scroll(&self, dy: i32) -> Result<(), String> {
        let session = self.session().await?;
        let result = session
            .proxy()
            .notify_pointer_axis_discrete(
                session.session(),
                Axis::Vertical,
                -dy,
                Default::default(),
            )
            .await
            .map_err(portal_error);
        drop(session);
        self.settle(result).await
    }

    async fn pointer_to(&self, x: f64, y: f64) -> Result<(), String> {
        let mut session = self.session().await?;
        session
            .proxy()
            .notify_pointer_motion_absolute(
                session.session(),
                session.stream_node(),
                x,
                y,
                Default::default(),
            )
            .await
            .map_err(portal_error)?;
        session.cursor = Some((x, y));
        Ok(())
    }

    async fn click_at(&self, x: f64, y: f64, double: bool) -> Result<(), String> {
        self.pointer_to(x, y).await?;
        let clicks = if double { 2 } else { 1 };
        for click in 0..clicks {
            if click > 0 {
                tokio::time::sleep(DOUBLE_CLICK_GAP).await;
            }
            for state in [KeyState::Pressed, KeyState::Released] {
                let session = self.session().await?;
                session
                    .proxy()
                    .notify_pointer_button(
                        session.session(),
                        LEFT_BUTTON,
                        state,
                        Default::default(),
                    )
                    .await
                    .map_err(portal_error)?;
                drop(session);
                tokio::time::sleep(PRESS_GAP).await;
            }
        }
        Ok(())
    }

    async fn tap(&self, keysym: i32, modifiers: &[i32]) -> Result<(), String> {
        for modifier in modifiers {
            self.keysym(*modifier, KeyState::Pressed).await?;
        }
        self.keysym(keysym, KeyState::Pressed).await?;
        tokio::time::sleep(KEY_GAP).await;
        self.keysym(keysym, KeyState::Released).await?;
        for modifier in modifiers.iter().rev() {
            self.keysym(*modifier, KeyState::Released).await?;
        }
        tokio::time::sleep(KEY_GAP).await;
        Ok(())
    }

    async fn keysym(&self, keysym: i32, state: KeyState) -> Result<(), String> {
        let session = self.session().await?;
        session
            .proxy()
            .notify_keyboard_keysym(session.session(), keysym, state, Default::default())
            .await
            .map_err(portal_error)
    }

    async fn settle(&self, result: Result<(), String>) -> Result<(), String> {
        self.marks().invalidate();
        if let Err(error) = &result {
            self.reset().await;
            return Err(format!("{error}. {SESSION_ENDED}"));
        }
        result
    }
}
