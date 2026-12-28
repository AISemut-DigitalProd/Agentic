#![allow(dead_code)]

use std::collections::VecDeque;
use std::sync::Mutex;

use agentic_core::gateway::{
    Button, ChatId, GatewayError, MessagePlatform, Photo, Update, VoiceMemo,
};
use agentic_core::scheduler::{
    DeliveryPort, DeliveryTarget, JobKind, JobPorts, JobReport, ScheduledJob, ScriptJobRunner,
    SkillReplayPort, StepFallback, execute_job,
};
use agentic_core::script_rpc::ScriptRun;
use agentic_core::skills::{EventKind, RecordedEvent, Recording};

pub const CHAT: i64 = 42;
pub const PLATFORM: &str = "telegram";

pub fn target() -> DeliveryTarget {
    DeliveryTarget {
        platform: PLATFORM.into(),
        chat: CHAT,
    }
}

pub fn step(label: &str) -> RecordedEvent {
    RecordedEvent {
        kind: EventKind::Click,
        selectors: Vec::new(),
        value: String::new(),
        label: label.into(),
        url: String::new(),
    }
}

#[derive(Default)]
pub struct FakeRunner {
    pub run: Option<ScriptRun>,
    pub seen: Vec<(String, String)>,
}

impl ScriptJobRunner for FakeRunner {
    fn run(&mut self, language: &str, source: &str) -> ScriptRun {
        self.seen.push((language.into(), source.into()));
        self.run.clone().expect("script run configured")
    }
}

#[derive(Default)]
pub struct FakeReplay {
    pub steps: Vec<RecordedEvent>,
    pub failing: Vec<String>,
    pub replayed: Vec<String>,
    pub output: String,
}

impl SkillReplayPort for FakeReplay {
    fn load(&mut self, _skill: &str) -> Result<Recording, String> {
        Ok(Recording {
            start_url: String::new(),
            events: self.steps.clone(),
        })
    }

    fn replay_step(&mut self, step: &RecordedEvent) -> Result<(), String> {
        self.replayed.push(step.label.clone());
        if self.failing.contains(&step.label) {
            return Err(format!("selector missing for {}", step.label));
        }
        Ok(())
    }

    fn collect_output(&mut self) -> String {
        self.output.clone()
    }
}

#[derive(Default)]
pub struct FakeFallback {
    pub recovered: Vec<String>,
    pub refuse: bool,
}

impl StepFallback for FakeFallback {
    fn recover(&mut self, step: &RecordedEvent, _error: &str) -> Result<(), String> {
        if self.refuse {
            return Err("llm could not recover".into());
        }
        self.recovered.push(step.label.clone());
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeDelivery {
    pub sent: Mutex<Vec<(DeliveryTarget, String)>>,
    pub fail: bool,
}

impl DeliveryPort for FakeDelivery {
    fn deliver(&self, target: &DeliveryTarget, text: &str) -> Result<(), String> {
        if self.fail {
            return Err("offline".into());
        }
        self.sent
            .lock()
            .unwrap()
            .push((target.clone(), text.into()));
        Ok(())
    }
}

#[derive(Default)]
pub struct FakePlatform {
    pub texts: Mutex<VecDeque<(i64, String)>>,
}

impl MessagePlatform for FakePlatform {
    fn send_text(&self, chat: ChatId, text: &str) -> Result<(), GatewayError> {
        self.texts.lock().unwrap().push_back((chat.0, text.into()));
        Ok(())
    }
    fn send_photo(&self, _chat: ChatId, _photo: &Photo) -> Result<(), GatewayError> {
        Ok(())
    }
    fn send_buttons(&self, _: ChatId, _: &str, _: &[Button]) -> Result<(), GatewayError> {
        Ok(())
    }
    fn poll_updates(&self, _offset: Option<i64>) -> Result<Vec<Update>, GatewayError> {
        Ok(Vec::new())
    }
    fn fetch_voice(&self, _voice: &VoiceMemo) -> Result<String, GatewayError> {
        Ok(String::new())
    }
    fn answer_callback(&self, _callback_id: &str) -> Result<(), GatewayError> {
        Ok(())
    }
}

pub struct Fakes {
    pub runner: FakeRunner,
    pub replay: FakeReplay,
    pub fallback: FakeFallback,
    pub delivery: FakeDelivery,
}

impl Fakes {
    pub fn new() -> Self {
        Self {
            runner: FakeRunner::default(),
            replay: FakeReplay::default(),
            fallback: FakeFallback::default(),
            delivery: FakeDelivery::default(),
        }
    }

    pub fn execute(&mut self, job: &ScheduledJob) -> JobReport {
        let mut ports = JobPorts {
            scripts: &mut self.runner,
            replay: &mut self.replay,
            fallback: &mut self.fallback,
            delivery: &self.delivery,
        };
        execute_job(job, &mut ports)
    }

    pub fn sent(&self) -> Vec<String> {
        let sent = self.delivery.sent.lock().unwrap();
        sent.iter().map(|(_, text)| text.clone()).collect()
    }
}

pub fn job(kind: JobKind, delivery: Option<DeliveryTarget>) -> ScheduledJob {
    ScheduledJob {
        kind,
        language: "python".into(),
        payload: "payload".into(),
        delivery,
        ..ScheduledJob::default()
    }
}

pub fn ok_run(output: &str) -> ScriptRun {
    ScriptRun {
        output: output.into(),
        calls: 0,
        error: None,
    }
}
