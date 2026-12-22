use crate::approval::AccountSites;

#[derive(Debug, Clone, Default)]
pub struct TrajectoryOptions {
    pub include_screenshots: bool,
    pub include_message_images: bool,
    pub overwrite: bool,
    pub account_sites: AccountSites,
}
