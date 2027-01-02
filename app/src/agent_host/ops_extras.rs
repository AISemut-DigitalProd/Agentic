#[path = "bot_daemon.rs"]
pub mod bot_daemon;
#[path = "ops_hermes_hub.rs"]
pub mod ops_hermes_hub;
#[path = "ops_hermes_memory.rs"]
pub mod ops_hermes_memory;
#[path = "ops_ide.rs"]
pub mod ops_ide;
#[path = "ops_ide_ai.rs"]
pub mod ops_ide_ai;
#[path = "ops_ide_projects.rs"]
pub mod ops_ide_projects;
#[path = "ops_ide_terminal.rs"]
pub mod ops_ide_terminal;
#[path = "ops_marketplace.rs"]
pub mod ops_marketplace;
#[path = "ops_motion.rs"]
pub mod ops_motion;
#[path = "ops_plugins_catalog.rs"]
pub mod ops_plugins_catalog;
#[path = "ops_obsidian.rs"]
pub mod ops_obsidian;
#[path = "ops_orchestrate.rs"]
pub mod ops_orchestrate;
#[path = "ops_pilot.rs"]
pub mod ops_pilot;
#[path = "ops_self_improve.rs"]
pub mod ops_self_improve;
#[path = "ops_swe.rs"]
pub mod ops_swe;
#[path = "ops_swe_review.rs"]
pub mod ops_swe_review;
#[path = "ops_vpn.rs"]
pub mod ops_vpn;

use serde_json::Value;
use tauri::AppHandle;

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    ops_hermes_hub::handle(app, op, payload)
        || ops_hermes_memory::handle(app, op, payload)
        || ops_ide::handle(app, op, payload)
        || ops_ide_ai::handle(app, op, payload)
        || ops_ide_projects::handle(app, op, payload)
        || ops_ide_terminal::handle(app, op, payload)
        || ops_marketplace::handle(app, op, payload)
        || ops_motion::handle(app, op, payload)
        || ops_obsidian::handle(app, op, payload)
        || ops_orchestrate::handle(app, op, payload)
        || ops_pilot::handle(app, op, payload)
        || ops_self_improve::handle(app, op, payload)
        || ops_swe::handle(app, op, payload)
        || ops_swe_review::handle(app, op, payload)
        || ops_vpn::handle(app, op, payload)
}
