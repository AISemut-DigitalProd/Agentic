mod body;
mod fetch;
mod ip;
mod policy;
mod target;

pub use body::TOO_LARGE;
pub use fetch::{FetchedText, fetch_text};
pub use ip::public_ip;
pub use policy::{FETCH_TIMEOUT, FetchPolicy, MAX_BODY_BYTES, MAX_REDIRECTS};
pub use target::NOT_PUBLIC;
