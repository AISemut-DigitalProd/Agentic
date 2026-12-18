mod consent;
mod json_kind;
mod site;
mod validate;

pub use consent::{
    CONSENT_HANDLER, Consent, REGISTER_TOOL, SITE_TOOLS_BLOCKED, WEBMCP_FLAG_ENV, consent_js,
    is_app_page, remember_site_consent, site_consent, webmcp_enabled, webmcp_flag_on,
};
pub use site::{
    NO_TOOL, RESULT_CHARS, SITE_REGISTRY, SITE_TOOLS_GUIDE, SiteTool, call_tool_js,
    invalid_arguments, list_tools_js, missing_tool, parse_site_tools, site_result,
    site_tools_summary,
};
pub use validate::validate_webmcp_args;
