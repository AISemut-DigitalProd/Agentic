use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gtk::{PRINT_SETTINGS_OUTPUT_FILE_FORMAT, PRINT_SETTINGS_OUTPUT_URI, PrintSettings};
use tauri::{Url, Webview};
use tokio::sync::oneshot;
use webkit2gtk::{PrintOperation, PrintOperationExt};

const PRINT_TO_FILE: &str = "Print to File";
const PDF_FORMAT: &str = "pdf";
const PRINT_TIMEOUT: Duration = Duration::from_secs(30);
const FILE_POLL: Duration = Duration::from_millis(100);
const FILE_POLLS: u32 = 50;
const PRINT_TIMED_OUT: &str = "PDF export timed out";
const PRINT_DROPPED: &str = "PDF export callback dropped";
const NO_FILE: &str = "PDF export finished without writing a file";

type PrintResult = Result<(), String>;
type PrintReply = Rc<RefCell<Option<(oneshot::Sender<PrintResult>, PrintOperation)>>>;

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

fn answer(reply: &PrintReply, result: PrintResult) {
    if let Some((sender, _operation)) = reply.borrow_mut().take() {
        let _ = sender.send(result);
    }
}

async fn wait_for_file(path: PathBuf) -> PrintResult {
    for _ in 0..FILE_POLLS {
        if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 0) {
            return Ok(());
        }
        tokio::time::sleep(FILE_POLL).await;
    }
    Err(NO_FILE.into())
}
