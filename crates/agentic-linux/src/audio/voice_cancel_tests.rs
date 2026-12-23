use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agentic_core::external::AudioTranscriber;

use super::tts::TtsPort;
use super::voice::{PushToTalk, VoiceRecorder};

const CLIP: &str = "/tmp/clip.wav";

#[derive(Default)]
struct Events(Mutex<Vec<String>>);

impl Events {
    fn push(&self, entry: &str) {
        self.0.lock().unwrap().push(entry.to_string());
    }

    fn list(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl VoiceRecorder for &Events {
    fn start(&self) -> Result<(), String> {
        self.push("start");
        Ok(())
    }

    fn stop(&self) -> Result<PathBuf, String> {
        self.push("stop");
        Ok(PathBuf::from(CLIP))
    }

    fn discard(&self, recording: &Path) {
        self.push(&format!("discard:{}", recording.display()));
    }
}

impl AudioTranscriber for &Events {
    fn transcribe(&self, _source: &str) -> Result<String, String> {
        self.push("transcribe");
        Ok("halo".into())
    }
}

impl TtsPort for &Events {
    fn speak(&self, _text: &str) -> Result<(), String> {
        self.push("speak");
        Ok(())
    }
}

#[test]
fn cancel_stops_and_discards_without_transcribing() {
    let events = Events::default();
    let talk = PushToTalk::new(&events, &events, &events);
    talk.press().unwrap();
    assert!(talk.is_recording());
    talk.cancel().unwrap();
    assert!(!talk.is_recording());
    assert_eq!(events.list(), ["start", "stop", "discard:/tmp/clip.wav"]);
}

#[test]
fn cancel_without_a_recording_does_nothing() {
    let events = Events::default();
    let talk = PushToTalk::new(&events, &events, &events);
    talk.cancel().unwrap();
    assert!(events.list().is_empty());
}

#[test]
fn a_new_recording_can_start_after_cancel() {
    let events = Events::default();
    let talk = PushToTalk::new(&events, &events, &events);
    talk.press().unwrap();
    talk.cancel().unwrap();
    talk.press().unwrap();
    assert_eq!(talk.release().unwrap(), "halo");
}
