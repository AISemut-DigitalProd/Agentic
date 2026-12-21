use serde_json::Value;

use crate::approval::{ConsentSpec, HostSource, Risk};
use crate::files::FileTools;

const DESCRIBE_IMAGE: &str = "describe_image";
const PATH_KEY: &str = "path";
const VIEW_IMAGE_TOOL: &str = "files.view_image";
const FILESYSTEM_HOST: &str = "filesystem";

pub(super) fn image_consent_spec(
    files: Option<&FileTools>,
    name: &str,
    action: &Value,
) -> Option<ConsentSpec> {
    if name != DESCRIBE_IMAGE {
        return None;
    }
    let raw = action[PATH_KEY].as_str().unwrap_or_default();
    let trusted = files.and_then(|files| files.resolve_image(raw).ok().map(|t| t.trusted));
    if trusted == Some(true) {
        return None;
    }
    Some(ConsentSpec {
        risk: Risk::External,
        tool: VIEW_IMAGE_TOOL.to_string(),
        host: HostSource::Fixed(FILESYSTEM_HOST),
    })
}
