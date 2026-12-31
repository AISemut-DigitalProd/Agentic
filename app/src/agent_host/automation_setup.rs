use std::sync::Arc;

use agentic_core::approval::Approvals;
use agentic_core::curator::{Curator, CuratorConfig};
use agentic_core::estop::EmergencyStop;
use agentic_core::files::FileTools;
use agentic_core::scheduler::{DeliveryPort, DeliveryTarget, ProductionJobExecutor, Scheduler};
use agentic_core::settings::{AgentSettings, AppPaths, home_dir};
use agentic_core::skills::SkillLibrary;
use agentic_core::ui_text;
use agentic_linux::script::LinuxScriptLauncher;
use tauri::AppHandle;

use super::HostRuntime;
use super::local_clock::local_clock;
use super::panel_ui::emit_log;

const PANEL_PLATFORM: &str = "panel";
const PANEL_CHAT: i64 = 0;

pub(super) fn app_estop(paths: &AppPaths) -> EmergencyStop {
    EmergencyStop::in_dir(&paths.config_dir)
}

pub(super) fn automation_scheduler(paths: &AppPaths) -> Scheduler {
    Scheduler::new(paths.schedules_file(), local_clock()).with_estop(app_estop(paths))
}

pub(super) fn attach_automation(
    runtime: HostRuntime,
    app: &AppHandle,
    paths: &AppPaths,
    settings: &AgentSettings,
) -> HostRuntime {
    runtime
        .with_estop(app_estop(paths))
        .with_curator(app_curator(paths), local_clock())
        .with_job_executor(Arc::new(job_executor(app, paths, settings)))
}

pub(super) fn app_curator(paths: &AppPaths) -> Curator {
    Curator::new(
        skill_library(paths),
        CuratorConfig::default(),
        local_clock(),
    )
}

fn skill_library(paths: &AppPaths) -> SkillLibrary {
    SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file())
}

fn job_executor(
    app: &AppHandle,
    paths: &AppPaths,
    settings: &AgentSettings,
) -> ProductionJobExecutor {
    ProductionJobExecutor::new(
        Arc::new(LinuxScriptLauncher::new()),
        FileTools::new(paths, &home_dir()),
        Approvals::from_paths(paths, settings.agent_auto_allow),
        skill_library(paths),
        Arc::new(PanelDelivery { app: app.clone() }),
    )
    .with_default_target(DeliveryTarget {
        platform: PANEL_PLATFORM.to_string(),
        chat: PANEL_CHAT,
    })
}

struct PanelDelivery {
    app: AppHandle,
}

impl DeliveryPort for PanelDelivery {
    fn deliver(&self, target: &DeliveryTarget, text: &str) -> Result<(), String> {
        let line = ui_text::render(
            ui_text::DELIVERY_PANEL_LOG,
            &[("platform", &target.platform), ("text", text)],
        );
        emit_log(&self.app, &line);
        Ok(())
    }
}
