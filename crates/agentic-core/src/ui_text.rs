mod agent_logs;
mod agent_status;
mod app_actions;
mod app_labels;
mod app_status;
mod automation_logs;
mod doctor_text;
mod english;
mod indonesian;
mod labels;
mod locale;
mod locales;
#[cfg(test)]
mod locale_tests;
mod safety_logs;
mod tool_logs;
mod translate;

pub use agent_logs::*;
pub use agent_status::*;
pub use app_actions::*;
pub use app_labels::*;
pub use app_status::*;
pub use automation_logs::*;
pub use doctor_text::*;
pub use labels::*;
pub use locale::*;
pub use safety_logs::*;
pub use tool_logs::*;
pub use translate::*;

pub type Entry = (&'static str, &'static str);

pub fn render(template: &str, values: &[(&str, &str)]) -> String {
    render_literal(localize(template), values)
}

fn render_literal(template: &str, values: &[(&str, &str)]) -> String {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        output.push_str(&rest[..start]);
        let after_open = &rest[start + 1..];
        let Some(end) = after_open.find('}') else {
            output.push('{');
            rest = after_open;
            continue;
        };
        let key = &after_open[..end];
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) {
            output.push_str(value);
            rest = &after_open[end + 1..];
        } else {
            output.push('{');
            rest = after_open;
        }
    }
    output.push_str(rest);
    output
}
