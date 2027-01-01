use serde_json::Value;

use super::outbound_data::outbound_data_spec;
use super::risk::{Risk, page_action_risk};
use crate::external::{
    PaperBananaRequest, is_read_only_command, opencli_args, parse_and_validate_args,
};
use crate::tools::is_read_only;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostSource {
    Page,
    ActionUrl,
    TabIndex,
    Fixed(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentSpec {
    pub risk: Risk,
    pub tool: String,
    pub host: HostSource,
}

const PAGE_ACTIONS: [&str; 13] = [
    "click", "dblclick", "click_xy", "hover", "drag", "type", "scroll", "press", "shortcut",
    "select", "check", "batch", "eval_js",
];
const SCHEDULE_LIST: &str = "list";
const WATCH_DEFAULT_OP: &str = "add";
const GOAL_LIST_OP: &str = "list";
const OPENCLI: &str = "opencli";
const MEMORY_EDITS: [&str; 2] = ["replace", "remove"];

pub fn consent_spec(name: &str, action: &Value) -> Option<ConsentSpec> {
    if PAGE_ACTIONS.contains(&name) {
        let tool = format!("browser.{name}");
        return Some(spec(
            page_action_risk(name, action),
            &tool,
            HostSource::Page,
        ));
    }
    if name == OPENCLI {
        return opencli_spec(action);
    }
    if let Some(spec) = dynamic_spec(name, action) {
        return Some(spec);
    }
    if let Some(spec) = outbound_data_spec(name, action) {
        return Some(spec);
    }
    if is_read_only(name) {
        return None;
    }
    fixed_spec(name, action)
}

fn fixed_spec(name: &str, action: &Value) -> Option<ConsentSpec> {
    use HostSource::{ActionUrl, Fixed, Page, TabIndex};
    use Risk::{External, Write};
    let (risk, tool, host) = match name {
        "navigate" => (Write, "browser.navigate", ActionUrl),
        "ask_cli_agent" => (External, "agent.ask_cli_agent", Fixed("cli_agents")),
        "open_tab" => (Write, "browser.open_tab", ActionUrl),
        "close_tab" => (Write, "browser.close_tab", TabIndex),
        "desktop_move" | "desktop_click" | "desktop_click_mark" | "desktop_scroll" => {
            (External, "desktop.mouse", Fixed("system"))
        }
        "desktop_type" | "desktop_type_mark" | "desktop_key" => {
            (External, "desktop.keyboard", Fixed("system"))
        }
        "desktop_focus" => (External, "desktop.focus", Fixed("system")),
        "applescript" => (External, "macos.applescript", Fixed("system")),
        "computer_use" if action["action"].as_str() != Some("snapshot") => {
            (External, "desktop.computer_use", Fixed("system"))
        }
        "bot_message" => (External, "gateway.bot_message", Fixed("gateway")),
        "transcribe_tab" => (Write, "agent.transcribe", Fixed("local")),
        "fibo" => (Write, "agent.fibo", Fixed("fibo")),
        "generate_image" => (External, "agent.generate_image", Fixed("images")),
        "paperbanana" if paperbanana_valid(action) => {
            (Write, "agent.paperbanana", Fixed("paperbanana"))
        }
        "find_files" => (External, "files.find", Fixed("filesystem")),
        "organize_files" => (Write, "files.organize", Fixed("filesystem")),
        "open_app" => (External, "app.open", Fixed("local")),
        "open_path" => (External, "path.open", Fixed("local")),
        "editor_open" => (External, "editor.open", Fixed("local")),
        "editor_patch" => (Write, "editor.patch", Fixed("workspace")),
        "apply_multi_patch" => (Write, "swe.apply_multi_patch", Fixed("workspace")),
        "swe_autonomous_run" => (Write, "swe.autonomous_run", Fixed("workspace")),
        "obsidian_remember" => (Write, "obsidian.remember", Fixed("obsidian")),
        "obsidian_sync" if action["op"].as_str() == Some("sync") => {
            (Write, "obsidian.sync", Fixed("obsidian"))
        }
        "write_file" => (Write, "file.write", Fixed("workspace")),
        "patch_file" => (Write, "file.patch", Fixed("workspace")),
        "execute_rust" => (Write, "rust.execute", Fixed("local")),
        "run_script" => (Write, "script.run", Fixed("local")),
        "execute_python" => (Write, "python.execute", Fixed("session")),
        "run_code" => (Write, "code.run", Fixed("local")),
        "terminal" => (Write, "terminal.run", Fixed("local")),
        "process_manage" if matches!(action["op"].as_str(), Some("start" | "stop")) => {
            (Write, "process.manage", Fixed("local"))
        }
        "create_skill" => (Write, "agent.create_skill", Page),
        "install_skill" => (External, "agent.install_skill", Page),
        "delete_skill" => (Write, "agent.delete_skill", Page),
        "install_mcp" => (External, "agent.install_mcp", Page),
        "remove_mcp" => (Write, "agent.remove_mcp", Page),
        "learn_skill" => (Write, "agent.learn_skill", Page),
        "evolve_skill" => (Write, "agent.evolve_skill", Page),
        "patch_skill" => (Write, "agent.patch_skill", Page),
        "delegate_task" => (External, "agent.delegate_task", Fixed("agents")),
        "parallel_subagents" => (External, "agent.parallel_subagents", Fixed("agents")),
        "run_workflow" => (External, "agent.run_workflow", Fixed("agents")),
        "swarm" if action["action"].as_str() != Some("status") => {
            (External, "agent.swarm", Fixed("agents"))
        }
        "schedule" if schedules_change(action) => (Write, "agent.schedule", Fixed("scheduler")),
        "watch_page" if watch_changes(action) => (Write, "agent.watch", Fixed("watch")),
        "rollback" if rollback_changes(action) => (Write, "agent.rollback", Fixed("workspace")),
        "goal_board" if goal_changes(action) => (Write, "agent.goals", Fixed("goals")),
        "memory" if edits_memory(action) => (Write, "agent.memory", Fixed("memory")),
        _ => return None,
    };
    Some(spec(risk, tool, host))
}

fn dynamic_spec(name: &str, action: &Value) -> Option<ConsentSpec> {
    let server = action["server"].as_str().unwrap_or_default();
    let tool = action["tool"].as_str().unwrap_or_default();
    let label = match name {
        "mcp" => format!("mcp.{server}.{tool}"),
        "mcp_resource" => format!("mcp.{server}.resource"),
        "mcp_prompt" => format!("mcp.{server}.prompt"),
        "webmcp" => format!("webmcp.{tool}"),
        _ => return None,
    };
    Some(spec(Risk::External, &label, HostSource::Page))
}

fn opencli_spec(action: &Value) -> Option<ConsentSpec> {
    let args = parse_and_validate_args(&opencli_args(action)).ok()?;
    let risk = if is_read_only_command(&args) {
        Risk::Read
    } else {
        Risk::Write
    };
    Some(spec(risk, "agent.opencli", HostSource::Fixed(OPENCLI)))
}

fn paperbanana_valid(action: &Value) -> bool {
    PaperBananaRequest::from_action(action).validate().is_ok()
}

fn schedules_change(action: &Value) -> bool {
    action["op"].as_str().unwrap_or(SCHEDULE_LIST) != SCHEDULE_LIST
}

fn rollback_changes(action: &Value) -> bool {
    action["op"].as_str().unwrap_or(SCHEDULE_LIST) != SCHEDULE_LIST
}

fn watch_changes(action: &Value) -> bool {
    action["op"].as_str().unwrap_or(WATCH_DEFAULT_OP) != SCHEDULE_LIST
}

fn edits_memory(action: &Value) -> bool {
    action["op"]
        .as_str()
        .is_some_and(|op| MEMORY_EDITS.contains(&op))
}

fn spec(risk: Risk, tool: &str, host: HostSource) -> ConsentSpec {
    ConsentSpec {
        risk,
        tool: tool.to_string(),
        host,
    }
}

fn goal_changes(action: &Value) -> bool {
    action["op"].as_str().unwrap_or(GOAL_LIST_OP) != GOAL_LIST_OP
}
