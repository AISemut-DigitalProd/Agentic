use std::collections::HashMap;

use serde_json::Value;

use super::metadata::{TIDY_TITLE_MAX, group_key, groupable_host, tidy};

pub const GROUP_COLORS: [&str; 6] = [
    "#4c9aff", "#30d158", "#bf5af2", "#ff9f0a", "#ff375f", "#64d2ff",
];

pub type TopicLabels = HashMap<String, String>;

pub fn decorate_session(mut session: Value, topics: &TopicLabels) -> Value {
    let mut groups: Vec<String> = Vec::new();
    let Some(tabs) = session["tabs"].as_array_mut() else {
        return session;
    };
    for tab in tabs.iter_mut() {
        decorate_tab(tab, topics, &mut groups);
    }
    session
}

fn decorate_tab(tab: &mut Value, topics: &TopicLabels, groups: &mut Vec<String>) {
    let url = tab["url"].as_str().unwrap_or_default().to_string();
    let custom = tab["custom_title"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if let Some(custom_title) = custom {
        tab["customTitle"] = Value::from(custom_title.clone());
        tab["tidyTitle"] = Value::from(custom_title);
    } else {
        let title = tab["title"].as_str().unwrap_or_default();
        tab["tidyTitle"] = Value::from(tidy(title, TIDY_TITLE_MAX));
    }
    let Some(group) = group_name(&url, topics) else {
        return;
    };
    tab["color"] = Value::from(group_color(&group, groups));
    tab["group"] = Value::from(group);
}

fn group_name(url: &str, topics: &TopicLabels) -> Option<String> {
    let host = groupable_host(url)?;
    Some(topics.get(url).cloned().unwrap_or_else(|| group_key(&host)))
}

fn group_color(group: &str, groups: &mut Vec<String>) -> &'static str {
    let index = match groups.iter().position(|known| known == group) {
        Some(index) => index,
        None => {
            groups.push(group.to_string());
            groups.len() - 1
        }
    };
    GROUP_COLORS[index % GROUP_COLORS.len()]
}
