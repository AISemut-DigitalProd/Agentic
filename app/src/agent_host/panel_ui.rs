use agentic_core::agent::AgentUi;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

use crate::window::AGENT_LABEL;

const LOG_EVENT: &str = "agentLog";
const STATUS_EVENT: &str = "agentStatus";
const STREAM_EVENT: &str = "agentStream";
const HYDRATE_EVENT: &str = "agentHydrate";
const OUTPUT_EVENT: &str = "agentOutput";
const OUTPUT_REMOVE_EVENT: &str = "agentOutputRemove";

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
    emit(app, LOG_EVENT, line);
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

fn emit<P: Serialize + Clone>(app: &AppHandle, event: &str, payload: P) {
    let _ = app.emit_to(AGENT_LABEL, event, payload);
}
