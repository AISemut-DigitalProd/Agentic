use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use agentic_core::external::AudioTranscriber;

use super::narrate::{Clock, MIN_GAP_MS, Narrator, spoken_sentence};
use super::piper::{PiperTts, piper_args};
use super::tts::{AudioPlayer, SpeechRunner, TtsPort};
use super::voice::{PushToTalk, VoiceRecorder};

#[derive(Default)]
struct Log(Mutex<Vec<String>>);

impl Log {
    fn push(&self, entry: String) {
        self.0.lock().unwrap().push(entry);
    }

    fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl SpeechRunner for &Log {
    fn run_with_stdin(&self, _program: &Path, args: &[String], input: &str) -> Result<(), String> {
        self.push(format!("synth:{input}:{}", args.len()));
        Ok(())
    }

    fn temp_wav_path(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/tmp/out.wav"))
    }

    fn remove_file(&self, path: &Path) {
        self.push(format!("remove:{}", path.display()));
    }
}

impl AudioPlayer for &Log {
    fn play(&self, wav: &Path) -> Result<(), String> {
        self.push(format!("play:{}", wav.display()));
        Ok(())
    }
}

impl TtsPort for &Log {
    fn speak(&self, text: &str) -> Result<(), String> {
        self.push(format!("speak:{text}"));
        Ok(())
    }
}

impl VoiceRecorder for &Log {
    fn start(&self) -> Result<(), String> {
        self.push("start".into());
        Ok(())
    }

    fn stop(&self) -> Result<PathBuf, String> {
        Ok(PathBuf::from("/tmp/rec.wav"))
    }

    fn discard(&self, recording: &Path) {
        self.push(format!("discard:{}", recording.display()));
    }
}

struct FixedTranscriber(&'static str);

impl AudioTranscriber for FixedTranscriber {
    fn transcribe(&self, _source: &str) -> Result<String, String> {
        Ok(self.0.into())
    }
}

struct FakeClock<'a>(&'a AtomicU64);

impl Clock for FakeClock<'_> {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

fn piper_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("piper"), "").unwrap();
    dir
}

#[test]
fn builds_piper_args() {
    let args = piper_args(Path::new("/v.onnx"), Path::new("/o.wav"));
    assert_eq!(args, ["--model", "/v.onnx", "--output_file", "/o.wav"]);
}

#[test]
fn piper_synthesizes_plays_and_cleans_up() {
    let log = Log::default();
    let dir = piper_dir();
    let tts = PiperTts::new(&log, &log, vec![dir.path().into()], Some("/v.onnx".into()));
    tts.speak(" halo ").unwrap();
    assert_eq!(
        log.entries(),
        ["synth:halo:4", "play:/tmp/out.wav", "remove:/tmp/out.wav"]
    );
}

#[test]
fn piper_reports_missing_binary_voice_and_text() {
    let log = Log::default();
    let empty = tempfile::tempdir().unwrap();
    let missing = PiperTts::new(&log, &log, vec![empty.path().into()], Some("/v".into()));
    assert!(missing.speak("x").unwrap_err().contains("Piper"));
    let dir = piper_dir();
    let no_voice = PiperTts::new(&log, &log, vec![dir.path().into()], None);
    assert!(
        no_voice
            .speak("x")
            .unwrap_err()
            .contains("AGENTIC_PIPER_VOICE")
    );
    assert!(no_voice.speak("  ").is_err());
}

#[test]
fn push_to_talk_runs_a_full_turn() {
    let log = Log::default();
    let talk = PushToTalk::new(&log, FixedTranscriber("buka firefox"), &log);
    talk.press().unwrap();
    let answer = talk.turn(|heard| Ok(format!("ok {heard}"))).unwrap();
    assert_eq!(answer, "ok buka firefox");
    assert_eq!(
        log.entries(),
        ["start", "discard:/tmp/rec.wav", "speak:ok buka firefox"]
    );
}

#[test]
fn push_to_talk_rejects_bad_sequences() {
    let log = Log::default();
    let talk = PushToTalk::new(&log, FixedTranscriber("  "), &log);
    assert!(talk.release().is_err());
    talk.press().unwrap();
    assert!(talk.press().is_err());
    assert!(talk.release().is_err());
}

#[test]
fn turns_steps_into_spoken_sentences() {
    assert_eq!(
        spoken_sentence("Open  Firefox").unwrap(),
        "Sekarang saya membuka Firefox"
    );
    assert_eq!(
        spoken_sentence("tombol Kirim").unwrap(),
        "Sekarang saya mengerjakan tombol Kirim"
    );
    assert!(spoken_sentence("   ").is_none());
}

#[test]
fn narrator_rate_limits_and_deduplicates() {
    let now = AtomicU64::new(0);
    let mut narrator = Narrator::new(FakeClock(&now));
    assert!(narrator.narrate("open Firefox").is_some());
    now.store(MIN_GAP_MS - 1, Ordering::SeqCst);
    assert!(narrator.narrate("click Kirim").is_none());
    now.store(MIN_GAP_MS, Ordering::SeqCst);
    assert!(narrator.narrate("click Kirim").is_some());
    now.store(MIN_GAP_MS * 3, Ordering::SeqCst);
    assert!(narrator.narrate("open Firefox").is_none());
}
