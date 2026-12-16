use std::time::Duration;

use gtk::cairo::{Context, Format, ImageSurface, Surface};
use gtk::gdk::pixbuf_get_from_surface;
use tauri::Webview;
use tokio::sync::oneshot;
use webkit2gtk::gio::Cancellable;
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};

const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(10);
const SNAPSHOT_TIMED_OUT: &str = "snapshot timed out";
const SNAPSHOT_DROPPED: &str = "snapshot callback dropped";
const NOT_AN_IMAGE: &str = "snapshot is not an image surface";
const NO_PIXBUF: &str = "snapshot could not be converted";
const PNG_FORMAT: &str = "png";
const JPEG_FORMAT: &str = "jpeg";
const ORIGIN: i32 = 0;

type SnapshotResult = Result<Vec<u8>, String>;

pub async fn snapshot_png(webview: &Webview) -> SnapshotResult {
    snapshot_encoded(webview, PNG_FORMAT).await
}

pub async fn snapshot_jpeg(webview: &Webview) -> SnapshotResult {
    snapshot_encoded(webview, JPEG_FORMAT).await
}

async fn snapshot_encoded(webview: &Webview, format: &'static str) -> SnapshotResult {
    let (sender, receiver) = oneshot::channel::<SnapshotResult>();
    webview
        .with_webview(move |platform| {
            platform.inner().snapshot(
                SnapshotRegion::Visible,
                SnapshotOptions::NONE,
                None::<&Cancellable>,
                move |result| {
                    let encoded = result
                        .map_err(|error| error.message().to_string())
                        .and_then(|surface| encode(surface, format));
                    let _ = sender.send(encoded);
                },
            );
        })
        .map_err(|error| error.to_string())?;
    match tokio::time::timeout(SNAPSHOT_TIMEOUT, receiver).await {
        Ok(Ok(encoded)) => encoded,
        Ok(Err(_)) => Err(SNAPSHOT_DROPPED.into()),
        Err(_) => Err(SNAPSHOT_TIMED_OUT.into()),
    }
}

fn encode(surface: Surface, format: &str) -> SnapshotResult {
    let snapshot = ImageSurface::try_from(surface).map_err(|_| NOT_AN_IMAGE.to_string())?;
    let image = opaque(&snapshot).map_err(|error| error.to_string())?;
    let pixbuf = pixbuf_get_from_surface(&image, ORIGIN, ORIGIN, image.width(), image.height())
        .ok_or_else(|| NO_PIXBUF.to_string())?;
    pixbuf
        .save_to_bufferv(format, &[])
        .map_err(|error| error.message().to_string())
}

fn opaque(snapshot: &ImageSurface) -> Result<ImageSurface, gtk::cairo::Error> {
    let flat = ImageSurface::create(Format::Rgb24, snapshot.width(), snapshot.height())?;
    let context = Context::new(&flat)?;
    context.set_source_surface(snapshot, f64::from(ORIGIN), f64::from(ORIGIN))?;
    context.paint()?;
    drop(context);
    Ok(flat)
}
