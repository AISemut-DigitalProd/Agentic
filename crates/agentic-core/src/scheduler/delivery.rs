use std::collections::HashMap;
use std::sync::Arc;

use super::job::DeliveryTarget;
use crate::gateway::{ChatId, MessagePlatform};

pub const UNKNOWN_PLATFORM_ERROR: &str = "No delivery platform registered for ";

pub trait DeliveryPort: Send + Sync {
    fn deliver(&self, target: &DeliveryTarget, text: &str) -> Result<(), String>;
}

#[derive(Default)]
pub struct PlatformDelivery {
    platforms: HashMap<String, Arc<dyn MessagePlatform>>,
}

impl PlatformDelivery {
    pub fn register(mut self, name: &str, platform: Arc<dyn MessagePlatform>) -> Self {
        self.platforms.insert(name.to_string(), platform);
        self
    }
}

impl DeliveryPort for PlatformDelivery {
    fn deliver(&self, target: &DeliveryTarget, text: &str) -> Result<(), String> {
        let platform = self
            .platforms
            .get(&target.platform)
            .ok_or_else(|| format!("{UNKNOWN_PLATFORM_ERROR}{}", target.platform))?;
        platform
            .send_text(ChatId(target.chat), text)
            .map_err(|error| error.to_string())
    }
}
