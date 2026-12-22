mod chunks;
mod commands;
mod detect;
mod format;
mod parse;
mod pipeline;
mod system;

pub use chunks::{CHUNK_SECS, Chunk, plan_chunks};
pub use commands::{ffmpeg_segment_args, whisper_args};
pub use detect::{find_binary, find_whisper, path_dirs};
pub use format::{format_line, format_timestamp};
pub use parse::parse_whisper_output;
pub use pipeline::{AudioProcess, MODEL_ENV, WhisperTranscriber};
pub use system::{SystemAudioProcess, system_transcriber};

#[cfg(test)]
mod tests;
