#[cfg(target_os = "linux")]
use std::cell::RefCell;
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::rc::Rc;
use std::time::Duration;

#[cfg(target_os = "linux")]
use gtk::{PRINT_SETTINGS_OUTPUT_FILE_FORMAT, PRINT_SETTINGS_OUTPUT_URI, PrintSettings};
#[cfg(target_os = "linux")]
use tauri::Url;
use tauri::Webview;
use tokio::sync::oneshot;
#[cfg(target_os = "linux")]
use webkit2gtk::{PrintOperation, PrintOperationExt};

#[cfg(target_os = "linux")]
const PRINT_TO_FILE: &str = "Print to File";
#[cfg(target_os = "linux")]
const PDF_FORMAT: &str = "pdf";
const PRINT_TIMEOUT: Duration = Duration::from_secs(30);
#[cfg(target_os = "linux")]
const FILE_POLL: Duration = Duration::from_millis(100);
#[cfg(target_os = "linux")]
const FILE_POLLS: u32 = 50;
const PRINT_TIMED_OUT: &str = "PDF export timed out";
const PRINT_DROPPED: &str = "PDF export callback dropped";
#[cfg(target_os = "linux")]
const NO_FILE: &str = "PDF export finished without writing a file";

type PrintResult = Result<(), String>;
#[cfg(target_os = "linux")]
type PrintReply = Rc<RefCell<Option<(oneshot::Sender<PrintResult>, PrintOperation)>>>;

#[cfg(target_os = "linux")]
pub async fn print_pdf(webview: &Webview, path: &Path) -> PrintResult {
    let uri = Url::from_file_path(path)
        .map_err(|_| format!("not an absolute path: {}", path.display()))?
        .to_string();
    let (sender, receiver) = oneshot::channel::<PrintResult>();
    webview
        .with_webview(move |platform| start_print(&platform.inner(), &uri, sender))
        .map_err(|error| error.to_string())?;
    match tokio::time::timeout(PRINT_TIMEOUT, receiver).await {
        Ok(Ok(Ok(()))) => wait_for_file(path.to_path_buf()).await,
        Ok(Ok(Err(error))) => Err(error),
        Ok(Err(_)) => Err(PRINT_DROPPED.into()),
        Err(_) => Err(PRINT_TIMED_OUT.into()),
    }
}

#[cfg(target_os = "macos")]
pub async fn print_pdf(webview: &Webview, path: &Path) -> PrintResult {
    use std::cell::RefCell;

    use block2::RcBlock;
    use objc2_foundation::{NSData, NSError};
    use objc2_web_kit::WKWebView;

    let (sender, receiver) = oneshot::channel::<Result<Vec<u8>, String>>();
    let sender = RefCell::new(Some(sender));
    webview
        .with_webview(move |platform| {
            let block = RcBlock::new(move |data: *mut NSData, error: *mut NSError| {
                let outcome = if !error.is_null() {
                    Err(unsafe { (*error).localizedDescription() }.to_string())
                } else if data.is_null() {
                    Err("PDF export returned empty data".into())
                } else {
                    Ok(unsafe { (*data).as_bytes_unchecked() }.to_vec())
                };
                if let Some(tx) = sender.borrow_mut().take() {
                    let _ = tx.send(outcome);
                }
            });
            unsafe {
                let view = &*(platform.inner() as *const WKWebView);
                view.createPDFWithConfiguration_completionHandler(None, &block);
            }
        })
        .map_err(|error| error.to_string())?;
    match tokio::time::timeout(PRINT_TIMEOUT, receiver).await {
        Ok(Ok(Ok(bytes))) => write_pdf(path, &bytes),
        Ok(Ok(Err(error))) => Err(error),
        Ok(Err(_)) => Err(PRINT_DROPPED.into()),
        Err(_) => Err(PRINT_TIMED_OUT.into()),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub async fn print_pdf(_webview: &Webview, _path: &Path) -> PrintResult {
    Err("PDF export is not implemented on this operating system".into())
}

#[cfg(target_os = "macos")]
fn write_pdf(path: &Path, bytes: &[u8]) -> PrintResult {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(path, bytes).map_err(|error| error.to_string())
}

#[cfg(target_os = "linux")]
fn start_print(view: &webkit2gtk::WebView, uri: &str, sender: oneshot::Sender<PrintResult>) {
    let settings = PrintSettings::new();
    settings.set_printer(PRINT_TO_FILE);
    settings.set(PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some(PDF_FORMAT));
    settings.set(PRINT_SETTINGS_OUTPUT_URI, Some(uri));
    let operation = PrintOperation::new(view);
    operation.set_print_settings(&settings);
    let reply: PrintReply = Rc::new(RefCell::new(Some((sender, operation.clone()))));
    let failed = reply.clone();
    operation.connect_failed(move |_, error| answer(&failed, Err(error.message().to_string())));
    operation.connect_finished(move |_| answer(&reply, Ok(())));
    operation.print();
}

#[cfg(target_os = "linux")]
fn answer(reply: &PrintReply, result: PrintResult) {
    if let Some((sender, _operation)) = reply.borrow_mut().take() {
        let _ = sender.send(result);
    }
}

#[cfg(target_os = "linux")]
async fn wait_for_file(path: PathBuf) -> PrintResult {
    for _ in 0..FILE_POLLS {
        if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 0) {
            return Ok(());
        }
        tokio::time::sleep(FILE_POLL).await;
    }
    Err(NO_FILE.into())
}
