mod capture;
mod gallery;
mod import_mcp;
mod opencli;
mod opencli_args;
mod paperbanana;
mod paperbanana_request;
mod runner;
mod toml_servers;
mod transcribe;
mod transcribe_job;

pub use capture::{MAX_CAPTURE, cap_output};
pub use gallery::{MAX_IMAGE_BYTES, wrap_png_gallery_html};
pub use import_mcp::{DiscoveredServer, McpImportReport, discover_mcp_servers, import_mcp_servers};
pub(crate) use opencli::{
    MAX_TIMEOUT_SECS as OPENCLI_MAX_TIMEOUT_SECS, MIN_TIMEOUT_SECS as OPENCLI_MIN_TIMEOUT_SECS,
};
pub use opencli::{
    OPENCLI_INSTALL_HINT, find_opencli_binary, opencli_observation, run_opencli_with_bin,
};
pub use opencli_args::{
    MAX_OPENCLI_ARGS, is_read_only_command, opencli_args, parse_and_validate_args,
};
pub use paperbanana::{
    PAPERBANANA_INSTALL_HINT, find_paperbanana_root, paperbanana_roots, run_paperbanana_with_root,
};
pub use paperbanana_request::PaperBananaRequest;
pub use runner::{ExternalRunner, PaperBananaJob, PaperBananaOutcome};
pub use transcribe::{AudioTranscriber, TRANSCRIBE_INSTALL_HINT};
pub use transcribe_job::{TranscribeRequest, transcribe_observation};
