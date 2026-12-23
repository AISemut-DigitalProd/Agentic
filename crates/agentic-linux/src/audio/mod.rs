mod chunks;
mod clock;
mod commands;
mod detect;
mod format;
mod narrate;
mod parse;
mod pipeline;
mod piper;
mod player;
mod recorder;
mod recorder_commands;
mod system;
mod tts;
mod verbs;
mod voice;
mod voice_system;

pub use chunks::{CHUNK_SECS, Chunk, plan_chunks};
pub use clock::SystemClock;
pub use commands::{ffmpeg_segment_args, whisper_args};
pub use detect::{find_binary, find_whisper, path_dirs};
pub use format::{format_line, format_timestamp, plain_speech};
pub use narrate::{Clock, MAX_SPOKEN_CHARS, MIN_GAP_MS, Narrator, spoken_sentence};
pub use parse::parse_whisper_output;
pub use pipeline::{AudioProcess, MODEL_ENV, WhisperTranscriber};
pub use piper::{PIPER, PiperTts, VOICE_ENV, piper_args};
pub use recorder::SystemVoiceRecorder;
pub use system::{SystemAudioProcess, resolve_model, system_transcriber};
pub use tts::{AudioPlayer, SpeechRunner, TtsPort};
pub use voice::{PushToTalk, VoiceRecorder};
pub use voice_system::{SystemAudioPlayer, SystemSpeechRunner, system_path_dirs, system_piper};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod voice_cancel_tests;
#[cfg(test)]
mod voice_tests;
