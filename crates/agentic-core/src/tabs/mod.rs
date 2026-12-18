mod grouping;
mod metadata;
mod registry;

pub use grouping::{GROUP_COLORS, TopicLabels, decorate_session};
pub use metadata::{
    MAX_TOPIC_CHARS, TIDY_TITLE_MAX, TOPIC_SYSTEM_PROMPT, clean_topic, group_key, groupable_host,
    tidy, topic_messages,
};
pub use registry::{Tab, TabRegistry};
