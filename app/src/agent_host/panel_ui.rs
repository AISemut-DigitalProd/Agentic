use agentic_core::agent::AgentUi;
use agentic_core::diagnostics::log_error;
use agentic_core::ui_text::localize;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use super::AgentHost;
use crate::window::AGENT_LABEL;

const LOG_EVENT: &str = "agentLog";
const STATUS_EVENT: &str = "agentStatus";
const STREAM_EVENT: &str = "agentStream";
const HYDRATE_EVENT: &str = "agentHydrate";
const USAGE_EVENT: &str = "agentUsage";
const OUTPUT_EVENT: &str = "agentOutput";
const OUTPUT_REMOVE_EVENT: &str = "agentOutputRemove";
const SETUP_BLOCKED_EVENT: &str = "agentSetupBlocked";
const WARNING_MARK: &str = "⚠";
const AGENT_LOG_SOURCE: &str = "agent";

#[derive(Clone)]
pub struct PanelUi {
    app: AppHandle,
}

impl PanelUi {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl AgentUi for PanelUi {
    fn log(&self, line: &str) {
        emit_log(&self.app, line);
    }

    fn status(&self, text: &str) {
        emit(&self.app, STATUS_EVENT, text);
    }

    fn stream_notice(&self, text: &str) {
        emit_stream(&self.app, text, "");
    }

    fn output(&self, item: &Value) {
        emit(&self.app, OUTPUT_EVENT, item.clone());
    }

    fn output_removed(&self, id: &str) {
        emit(&self.app, OUTPUT_REMOVE_EVENT, id);
    }
}

pub fn emit_log(app: &AppHandle, line: &str) {
    let line = localize(line);
    if line.starts_with(WARNING_MARK) {
        log_error(AGENT_LOG_SOURCE, line);
    }
    if let Some(host) = app.try_state::<AgentHost>() {
        host.session().record_log(line);
    }
    emit(app, LOG_EVENT, line);
}

pub fn emit_setup_blocked(app: &AppHandle, text: &str, reason: &str) {
    emit(
        app,
        SETUP_BLOCKED_EVENT,
        json!({"text": text, "reason": localize(reason)}),
    );
}

pub fn emit_stream(app: &AppHandle, think: &str, content: &str) {
    emit(
        app,
        STREAM_EVENT,
        json!({"think": think, "content": content}),
    );
}

pub fn emit_hydrate(app: &AppHandle, payload: &Value) {
    emit(app, HYDRATE_EVENT, payload);
}

pub fn emit_usage(app: &AppHandle, input: u64, output: u64, cache: u64) {
    if let Some(host) = app.try_state::<AgentHost>() {
        host.session().record_usage(input, output, cache);
    }
    emit(
        app,
        USAGE_EVENT,
        json!({"input": input, "output": output, "cache": cache}),
    );
}

pub fn emit<P: Serialize + Clone>(app: &AppHandle, event: &str, payload: P) {
    let _ = app.emit_to(AGENT_LABEL, event, payload);
}
