mod diff;
mod snapshot;

#[cfg(test)]
mod tests;

pub use diff::{NO_CHANGE, describe_change};
pub use snapshot::ScreenSnapshot;
