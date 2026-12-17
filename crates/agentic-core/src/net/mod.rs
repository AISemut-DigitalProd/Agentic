mod body;
mod ddg;
mod fetch;
mod html_text;
mod ip;
mod page_extract;
mod policy;
mod research;
mod target;

pub use body::TOO_LARGE;
pub use ddg::{MAX_SEARCH_RESULTS, parse_ddg_results, unwrap_ddg_url};
pub use fetch::{FetchedText, fetch_text};
pub use html_text::html_to_text;
pub use ip::public_ip;
pub use page_extract::{PageExtract, compact_json_body, extract_title_and_links, is_http_url};
pub use policy::{FETCH_TIMEOUT, FetchPolicy, MAX_BODY_BYTES, MAX_REDIRECTS};
pub use research::{
    DDG_SEARCH_ENDPOINT, DEFAULT_SEARCH_LIMIT, EMPTY_SEARCH_QUERY, INVALID_EXTRACT_URL,
    valid_extract_url, web_extract, web_extract_report, web_search, web_search_report,
};
pub use target::NOT_PUBLIC;
