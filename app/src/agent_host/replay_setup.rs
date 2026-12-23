use std::sync::Arc;

use agentic_core::agent::{ReplayRecorder, StepCapture};
use agentic_core::replay::{ReplayStore, Thumbnailer};
use agentic_core::settings::AppPaths;
use gtk::gdk_pixbuf::prelude::PixbufLoaderExt;
use gtk::gdk_pixbuf::{InterpType, PixbufLoader};
use tauri::AppHandle;

use crate::bridge::snapshot_png;
use crate::tabs::agent_webview;

const JPEG_FORMAT: &str = "jpeg";
const JPEG_QUALITY_KEY: &str = "quality";
const JPEG_QUALITY: &str = "70";

pub struct PixbufThumbnailer;

impl Thumbnailer for PixbufThumbnailer {
    fn jpeg_thumbnail(&self, image: &[u8], max_width: u32) -> Option<Vec<u8>> {
        let loader = PixbufLoader::new();
        loader.write(image).ok()?;
        loader.close().ok()?;
        let pixbuf = loader.pixbuf()?;
        let (width, height) = (pixbuf.width(), pixbuf.height());
        let limit = i32::try_from(max_width).ok()?;
        let scaled = if width > limit && width > 0 {
            let scaled_height = (i64::from(height) * i64::from(limit) / i64::from(width)).max(1);
            pixbuf.scale_simple(
                limit,
                i32::try_from(scaled_height).ok()?,
                InterpType::Bilinear,
            )?
        } else {
            pixbuf
        };
        scaled
            .save_to_bufferv(JPEG_FORMAT, &[(JPEG_QUALITY_KEY, JPEG_QUALITY)])
            .ok()
    }
}

struct AgentTabCapture {
    app: AppHandle,
}

impl StepCapture for AgentTabCapture {
    fn screenshot_png(&self) -> Option<Vec<u8>> {
        let webview = agent_webview(&self.app)?;
        tauri::async_runtime::block_on(snapshot_png(&webview)).ok()
    }
}

pub fn replay_recorder(app: &AppHandle, paths: &AppPaths) -> ReplayRecorder {
    ReplayRecorder::new(
        ReplayStore::at(paths.replay_dir()),
        Arc::new(PixbufThumbnailer),
        Arc::new(AgentTabCapture { app: app.clone() }),
    )
}
