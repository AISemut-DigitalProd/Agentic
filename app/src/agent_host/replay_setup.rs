use std::sync::Arc;

use agentic_core::agent::{ReplayRecorder, StepCapture};
use agentic_core::replay::{ReplayStore, Thumbnailer};
use agentic_core::settings::AppPaths;
#[cfg(target_os = "linux")]
use gtk::gdk_pixbuf::prelude::PixbufLoaderExt;
#[cfg(target_os = "linux")]
use gtk::gdk_pixbuf::{InterpType, Pixbuf, PixbufLoader};
use tauri::AppHandle;

use crate::bridge::snapshot_png;
use crate::tabs::agent_webview;

#[cfg(target_os = "linux")]
const JPEG_FORMAT: &str = "jpeg";
#[cfg(target_os = "linux")]
const JPEG_QUALITY_KEY: &str = "quality";
#[cfg(target_os = "linux")]
const JPEG_QUALITY: &str = "70";

pub struct PixbufThumbnailer;

#[cfg(target_os = "linux")]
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
        if is_blank(&scaled) {
            return None;
        }
        scaled
            .save_to_bufferv(JPEG_FORMAT, &[(JPEG_QUALITY_KEY, JPEG_QUALITY)])
            .ok()
    }
}

#[cfg(target_os = "macos")]
impl Thumbnailer for PixbufThumbnailer {
    fn jpeg_thumbnail(&self, image: &[u8], max_width: u32) -> Option<Vec<u8>> {
        use objc2::AnyThread;
        use objc2::runtime::ProtocolObject;
        use objc2_app_kit::{
            NSBitmapImageFileType, NSBitmapImageRep, NSGraphicsContext, NSImage,
            NSImageCompressionFactor,
        };
        use objc2_foundation::{NSData, NSDictionary, NSNumber, NSPoint, NSRect, NSSize};

        let data = NSData::with_bytes(image);
        let source = NSBitmapImageRep::imageRepWithData(&data)?;
        let width = source.pixelsWide() as f64;
        let height = source.pixelsHigh() as f64;
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let target_w = width.min(f64::from(max_width));
        let target_h = (height * target_w / width).max(1.0);
        let ns_image = NSImage::initWithData(NSImage::alloc(), &data)?;
        let resized = NSImage::initWithSize(NSImage::alloc(), NSSize::new(target_w, target_h));
        #[allow(deprecated)]
        resized.lockFocus();
        let src_rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));
        let dst_rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(target_w, target_h));
        ns_image.drawInRect_fromRect_operation_fraction(
            dst_rect,
            src_rect,
            objc2_app_kit::NSCompositingOperation::Copy,
            1.0,
        );
        let _ = NSGraphicsContext::currentContext();
        #[allow(deprecated)]
        resized.unlockFocus();
        let tiff = resized.TIFFRepresentation()?;
        let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
        let quality = NSNumber::new_f64(0.7);
        let props = unsafe {
            NSDictionary::dictionaryWithObject_forKey(
                quality.as_ref(),
                ProtocolObject::from_ref(NSImageCompressionFactor),
            )
        };
        let encoded =
            unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::JPEG, &props) }?;
        Some(unsafe { encoded.as_bytes_unchecked() }.to_vec())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
impl Thumbnailer for PixbufThumbnailer {
    fn jpeg_thumbnail(&self, _image: &[u8], _max_width: u32) -> Option<Vec<u8>> {
        None
    }
}

#[cfg(target_os = "linux")]
fn is_blank(pixbuf: &Pixbuf) -> bool {
    let bytes = pixbuf.read_pixel_bytes();
    let channels = usize::try_from(pixbuf.n_channels()).unwrap_or(1).max(1);
    let row_bytes = usize::try_from(pixbuf.width()).unwrap_or(0) * channels;
    let stride = usize::try_from(pixbuf.rowstride())
        .unwrap_or(row_bytes)
        .max(1);
    let Some(first) = bytes.get(..channels) else {
        return true;
    };
    bytes
        .chunks(stride)
        .flat_map(|row| row[..row_bytes.min(row.len())].chunks(channels))
        .all(|pixel| pixel == first)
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
