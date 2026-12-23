#[path = "support/no_llm_fakes.rs"]
mod no_llm_fakes;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use agentic_core::approval::Approvals;
use agentic_core::code::CancelFlag;
use agentic_core::files::FileTools;
use agentic_core::scheduler::{
    DeliveryPort, JobKind, ProductionJobExecutor, SKILL_MISSING_ERROR, ScheduledJobExecutor,
    UNSUPPORTED_LANGUAGE_ERROR,
};
use agentic_core::script_rpc::{ScriptLauncher, ScriptProcess};
use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;
use no_llm_fakes::{FakeDelivery, job, target};
use tempfile::TempDir;

const SCRIPT_OUTPUT: &str = "hello from sandbox";

type Spawned = Arc<Mutex<Vec<(String, String)>>>;

struct FakeProcess {
    spawned: Spawned,
}

impl ScriptProcess for FakeProcess {
    fn spawn(&mut self, language: &str, source: &str) -> Result<(), String> {
        self.spawned
            .lock()
            .unwrap()
            .push((language.into(), source.into()));
        Ok(())
    }

    fn send_line(&mut self, _line: &str) -> Result<(), String> {
        Ok(())
    }

    fn recv_line(&mut self) -> Option<String> {
        None
    }

    fn finish(&mut self) -> String {
        SCRIPT_OUTPUT.into()
    }
}

#[derive(Default)]
struct FakeLauncher {
    spawned: Spawned,
}

impl ScriptLauncher for FakeLauncher {
    fn launch(
        &self,
        _work_dir: PathBuf,
        _timeout_secs: u64,
        _cancel: &CancelFlag,
    ) -> Box<dyn ScriptProcess + Send> {
        Box::new(FakeProcess {
            spawned: self.spawned.clone(),
        })
    }
}

struct Setup {
    executor: ProductionJobExecutor,
    launcher: Arc<FakeLauncher>,
    delivery: Arc<FakeDelivery>,
    library: SkillLibrary,
    _dir: TempDir,
}

fn setup() -> Setup {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    let launcher = Arc::new(FakeLauncher::default());
    let delivery = Arc::new(FakeDelivery::default());
    let executor = ProductionJobExecutor::new(
        launcher.clone(),
        FileTools::new(&paths, dir.path()),
        Approvals::default(),
        library.clone(),
        delivery.clone() as Arc<dyn DeliveryPort>,
    )
    .with_default_target(target());
    Setup {
        executor,
        launcher,
        delivery,
        library,
        _dir: dir,
    }
}

#[test]
fn script_job_runs_in_the_launcher_and_delivers_to_the_default_target() {
    let setup = setup();
    let report = setup.executor.execute(&job(JobKind::Script, None));
    assert_eq!(report.output, SCRIPT_OUTPUT);
    assert!(report.delivered);
    let spawned = setup.launcher.spawned.lock().unwrap();
    assert_eq!(spawned[0], ("python".to_string(), "payload".to_string()));
    let sent = setup.delivery.sent.lock().unwrap();
    assert_eq!(sent[0], (target(), SCRIPT_OUTPUT.to_string()));
}

#[test]
fn unsupported_language_is_rejected_before_launch() {
    let setup = setup();
    let mut scheduled = job(JobKind::Script, None);
    scheduled.language = "ruby".into();
    let report = setup.executor.execute(&scheduled);
    assert_eq!(report.error.as_deref(), Some(UNSUPPORTED_LANGUAGE_ERROR));
    assert!(setup.launcher.spawned.lock().unwrap().is_empty());
}

#[test]
fn skill_job_requires_an_installed_skill_then_hands_over_to_the_agent() {
    let setup = setup();
    let mut scheduled = job(JobKind::Skill, None);
    scheduled.payload = "cek-harga".into();
    let missing = setup.executor.execute(&scheduled);
    assert_eq!(
        missing.error.as_deref(),
        Some(format!("{SKILL_MISSING_ERROR}cek-harga").as_str())
    );
    assert!(!missing.needs_agent);

    std::fs::create_dir_all(setup.library.dir()).unwrap();
    std::fs::write(setup.library.dir().join("cek-harga.md"), "# Cek\nsteps\n").unwrap();
    let found = setup.executor.execute(&scheduled);
    assert!(found.needs_agent);
    assert!(found.error.is_none());
}
