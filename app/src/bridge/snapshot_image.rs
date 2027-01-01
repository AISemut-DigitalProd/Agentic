use std::time::Duration;

#[cfg(target_os = "linux")]
use gtk::cairo::{Context, Format, ImageSurface, Surface};
#[cfg(target_os = "linux")]
use gtk::gdk::pixbuf_get_from_surface;
use tauri::Webview;
use tokio::sync::oneshot;
#[cfg(target_os = "linux")]
use webkit2gtk::gio::Cancellable;
#[cfg(target_os = "linux")]
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};

const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(10);
const SNAPSHOT_TIMED_OUT: &str = "snapshot timed out";
const SNAPSHOT_DROPPED: &str = "snapshot callback dropped";
#[cfg(target_os = "linux")]
const NOT_AN_IMAGE: &str = "snapshot did not return an image surface";
#[cfg(target_os = "linux")]
const NO_PIXBUF: &str = "snapshot could not be converted";
const PNG_FORMAT: &str = "png";
const JPEG_FORMAT: &str = "jpeg";
#[cfg(target_os = "linux")]
const ORIGIN: i32 = 0;

type SnapshotResult = Result<Vec<u8>, String>;

pub async fn snapshot_png(webview: &Webview) -> SnapshotResult {
    snapshot_encoded(webview, PNG_FORMAT).await
}

pub async fn snapshot_jpeg(webview: &Webview) -> SnapshotResult {
    snapshot_encoded(webview, JPEG_FORMAT).await
}

#[cfg(target_os = "linux")]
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
    await_snapshot(receiver).await
}

#[cfg(target_os = "macos")]
async fn snapshot_encoded(webview: &Webview, format: &'static str) -> SnapshotResult {
    use std::cell::RefCell;

    use block2::RcBlock;
    use objc2_app_kit::NSImage;
    use objc2_foundation::NSError;
    use objc2_web_kit::WKWebView;

    let (sender, receiver) = oneshot::channel::<SnapshotResult>();
    let sender = RefCell::new(Some(sender));
    webview
        .with_webview(move |platform| {
            let block = RcBlock::new(move |image: *mut NSImage, error: *mut NSError| {
                let encoded = unsafe { encode_ns_image(image, error, format) };
                if let Some(tx) = sender.borrow_mut().take() {
                    let _ = tx.send(encoded);
                }
            });
            unsafe {
                let view = &*(platform.inner() as *const WKWebView);
                view.takeSnapshotWithConfiguration_completionHandler(None, &block);
            }
        })
        .map_err(|error| error.to_string())?;
    await_snapshot(receiver).await
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
async fn snapshot_encoded(_webview: &Webview, _format: &'static str) -> SnapshotResult {
    Err("snapshot is not implemented on this operating system".into())
}

async fn await_snapshot(receiver: oneshot::Receiver<SnapshotResult>) -> SnapshotResult {
    match tokio::time::timeout(SNAPSHOT_TIMEOUT, receiver).await {
        Ok(Ok(encoded)) => encoded,
        Ok(Err(_)) => Err(SNAPSHOT_DROPPED.into()),
        Err(_) => Err(SNAPSHOT_TIMED_OUT.into()),
    }
}

#[cfg(target_os = "macos")]
unsafe fn encode_ns_image(
    image: *mut objc2_app_kit::NSImage,
    error: *mut objc2_foundation::NSError,
    format: &str,
) -> SnapshotResult {
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep};
    use objc2_foundation::NSDictionary;

    if !error.is_null() {
        return Err(unsafe { (*error).localizedDescription() }.to_string());
    }
    if image.is_null() {
        return Err("snapshot returned empty image".into());
    }
    let tiff = unsafe { (*image).TIFFRepresentation() }
        .ok_or_else(|| "snapshot TIFF representation missing".to_string())?;
    let rep = NSBitmapImageRep::imageRepWithData(&tiff)
        .ok_or_else(|| "snapshot bitmap conversion failed".to_string())?;
    let file_type = if format == PNG_FORMAT {
        NSBitmapImageFileType::PNG
    } else {
        NSBitmapImageFileType::JPEG
    };
    let props = NSDictionary::new();
    let encoded = unsafe { rep.representationUsingType_properties(file_type, &props) }
        .ok_or_else(|| "snapshot encoding failed".to_string())?;
    Ok(unsafe { encoded.as_bytes_unchecked() }.to_vec())
}

#[cfg(target_os = "linux")]
fn encode(surface: Surface, format: &str) -> SnapshotResult {
    let snapshot = ImageSurface::try_from(surface).map_err(|_| NOT_AN_IMAGE.to_string())?;
    let image = opaque(&snapshot).map_err(|error| error.to_string())?;
    let pixbuf = pixbuf_get_from_surface(&image, ORIGIN, ORIGIN, image.width(), image.height())
        .ok_or_else(|| NO_PIXBUF.to_string())?;
    pixbuf
        .save_to_bufferv(format, &[])
        .map_err(|error| error.message().to_string())
}

#[cfg(target_os = "linux")]
fn opaque(snapshot: &ImageSurface) -> Result<ImageSurface, gtk::cairo::Error> {
    let flat = ImageSurface::create(Format::Rgb24, snapshot.width(), snapshot.height())?;
    let context = Context::new(&flat)?;
    context.set_source_surface(snapshot, f64::from(ORIGIN), f64::from(ORIGIN))?;
    context.paint()?;
    drop(context);
    Ok(flat)
}
