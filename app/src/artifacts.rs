use std::path::Path;

use tauri::http::{Request, Response, StatusCode, header};
use tauri::{Manager, Runtime, UriSchemeContext};

use crate::state::AppState;

pub const ARTIFACT_SCHEME: &str = "agentic-artifact";
const HTML_TYPE: &str = "text/html; charset=utf-8";
const TEXT_TYPE: &str = "text/plain; charset=utf-8";
const HTML_SUFFIX: &str = ".html";
const NOT_FOUND: &str = "artifact not found";
pub const ARTIFACT_CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob: https:; font-src data:; media-src data: blob:; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'";

pub fn serve_artifact<R: Runtime>(
    context: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let name = request.uri().path().trim_start_matches('/');
    let dir = context
        .app_handle()
        .state::<AppState>()
        .paths
        .artifacts_dir();
    match artifact_name(name).and_then(|name| std::fs::read(dir.join(name)).ok()) {
        Some(body) => respond(StatusCode::OK, HTML_TYPE, body),
        None => respond(StatusCode::NOT_FOUND, TEXT_TYPE, NOT_FOUND.into()),
    }
}

pub fn artifact_name(raw: &str) -> Option<&str> {
    let stem = raw.strip_suffix(HTML_SUFFIX)?;
    let safe = !stem.is_empty()
        && stem
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_');
    (safe && Path::new(raw).components().count() == 1).then_some(raw)
}

fn respond(status: StatusCode, content_type: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_SECURITY_POLICY, ARTIFACT_CSP)
        .body(body)
        .unwrap_or_default()
}
