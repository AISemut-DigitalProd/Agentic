use std::path::Path;

use super::chunks::CHUNK_SECS;

pub const SEGMENT_PREFIX: &str = "chunk_";
pub const SEGMENT_EXTENSION: &str = "wav";
const SAMPLE_RATE: &str = "16000";
const MONO_CHANNELS: &str = "1";
const PCM_CODEC: &str = "pcm_s16le";

pub fn segment_pattern(workdir: &Path) -> String {
    workdir
        .join(format!("{SEGMENT_PREFIX}%05d.{SEGMENT_EXTENSION}"))
        .to_string_lossy()
        .into_owned()
}

pub fn ffmpeg_segment_args(source: &str, workdir: &Path) -> Vec<String> {
    [
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-i",
        source,
        "-vn",
        "-ac",
        MONO_CHANNELS,
        "-ar",
        SAMPLE_RATE,
        "-c:a",
        PCM_CODEC,
        "-f",
        "segment",
        "-segment_time",
        &CHUNK_SECS.to_string(),
        &segment_pattern(workdir),
    ]
    .iter()
    .map(|part| part.to_string())
    .collect()
}

pub fn whisper_args(model: &Path, segment: &Path) -> Vec<String> {
    vec![
        "-m".into(),
        model.to_string_lossy().into_owned(),
        "-f".into(),
        segment.to_string_lossy().into_owned(),
        "-nt".into(),
        "-np".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn ffmpeg_args_segment_into_thirty_second_wavs() {
        let args = ffmpeg_segment_args("talk.mp3", &PathBuf::from("/tmp/work"));
        let joined = args.join(" ");
        assert!(joined.contains("-i talk.mp3"));
        assert!(joined.contains("-segment_time 30"));
        assert!(joined.contains("-ar 16000"));
        assert_eq!(args.last().unwrap(), "/tmp/work/chunk_%05d.wav");
    }

    #[test]
    fn whisper_args_carry_model_and_segment() {
        let args = whisper_args(
            &PathBuf::from("/m/base.bin"),
            &PathBuf::from("/tmp/work/chunk_00000.wav"),
        );
        assert_eq!(
            args[..4],
            ["-m", "/m/base.bin", "-f", "/tmp/work/chunk_00000.wav"]
        );
        assert!(args.contains(&"-nt".to_string()));
    }
}
