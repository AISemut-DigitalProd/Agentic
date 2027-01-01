#[cfg(target_os = "linux")]
use ashpd::desktop::remote_desktop::{DeviceType, RemoteDesktop, SelectDevicesOptions};
#[cfg(target_os = "linux")]
use ashpd::desktop::screencast::{Screencast, SelectSourcesOptions, SourceType};
#[cfg(target_os = "linux")]
use ashpd::desktop::{PersistMode, ResponseError, Session};

use super::token::RestoreTokenStore;

pub const PERMISSION_DECLINED: &str = "GNOME remote desktop permission was declined. Ask the user to allow AISemut_Agentic to control the desktop, then retry.";
pub const NO_SCREEN_STREAM: &str = "GNOME did not share a screen for the remote desktop session.";
#[cfg(target_os = "linux")]
const PORTAL_FAILED: &str = "GNOME remote desktop portal failed";
#[cfg(not(target_os = "linux"))]
const UNSUPPORTED_OS: &str =
    "Desktop remote control is not yet available on this operating system.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenArea {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[cfg(target_os = "linux")]
pub struct RemoteSession {
    proxy: RemoteDesktop,
    session: Session<RemoteDesktop>,
    stream: u32,
    pub area: ScreenArea,
    pub restored: bool,
    pub cursor: Option<(f64, f64)>,
}

#[cfg(target_os = "linux")]
impl RemoteSession {
    pub fn proxy(&self) -> &RemoteDesktop {
        &self.proxy
    }

    pub fn session(&self) -> &Session<RemoteDesktop> {
        &self.session
    }

    pub fn stream_node(&self) -> u32 {
        self.stream
    }
}

#[cfg(not(target_os = "linux"))]
pub struct RemoteSession {
    pub area: ScreenArea,
    pub restored: bool,
    pub cursor: Option<(f64, f64)>,
}

#[cfg(target_os = "linux")]
pub async fn open_session(tokens: &RestoreTokenStore) -> Result<RemoteSession, String> {
    let previous = tokens.load();
    let attempt = start_session(previous.as_deref()).await;
    let (session, token) = match attempt {
        Err(_) if previous.is_some() => {
            tokens.clear();
            start_session(None).await?
        }
        other => other?,
    };
    if let Some(token) = token {
        tokens.save(&token)?;
    }
    Ok(session)
}

#[cfg(not(target_os = "linux"))]
pub async fn open_session(_tokens: &RestoreTokenStore) -> Result<RemoteSession, String> {
    Err(UNSUPPORTED_OS.to_string())
}

#[cfg(target_os = "linux")]
async fn start_session(token: Option<&str>) -> Result<(RemoteSession, Option<String>), String> {
    let proxy = RemoteDesktop::new().await.map_err(portal_error)?;
    let screencast = Screencast::new().await.map_err(portal_error)?;
    let session = proxy
        .create_session(Default::default())
        .await
        .map_err(portal_error)?;
    let devices = SelectDevicesOptions::default()
        .set_devices(DeviceType::KEYBOARD | DeviceType::POINTER)
        .set_persist_mode(PersistMode::ExplicitlyRevoked)
        .set_restore_token(token);
    proxy
        .select_devices(&session, devices)
        .await
        .map_err(portal_error)?;
    let sources = SelectSourcesOptions::default()
        .set_sources(SourceType::MONITOR)
        .set_multiple(false);
    screencast
        .select_sources(&session, sources)
        .await
        .map_err(portal_error)?;
    let selected = proxy
        .start(&session, None, Default::default())
        .await
        .map_err(portal_error)?
        .response()
        .map_err(portal_error)?;
    let stream = selected.streams().first().ok_or(NO_SCREEN_STREAM)?;
    let (x, y) = stream.position().unwrap_or_default();
    let (width, height) = stream.size().unwrap_or_default();
    let remote = RemoteSession {
        stream: stream.pipe_wire_node_id(),
        area: ScreenArea {
            x,
            y,
            width,
            height,
        },
        restored: token.is_some(),
        cursor: None,
        proxy,
        session,
    };
    Ok((remote, selected.restore_token().map(str::to_string)))
}

#[cfg(target_os = "linux")]
pub(super) fn portal_error(error: ashpd::Error) -> String {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => PERMISSION_DECLINED.to_string(),
        other => format!("{PORTAL_FAILED}: {other}"),
    }
}
