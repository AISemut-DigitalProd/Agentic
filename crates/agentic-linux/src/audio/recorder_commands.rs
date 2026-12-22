use std::path::{Path, PathBuf};

use super::detect::find_binary;

pub const PW_RECORD: &str = "pw-record";
pub const ARECORD: &str = "arecord";
const SAMPLE_RATE: &str = "16000";
const CHANNELS: &str = "1";
const ALSA_FORMAT: &str = "S16_LE";
const ALSA_FILE_TYPE: &str = "wav";

#[derive(Debug, PartialEq, Eq)]
pub struct RecorderCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
}

pub fn pw_record_args(output: &Path) -> Vec<String> {
    vec![
        "--rate".into(),
        SAMPLE_RATE.into(),
        "--channels".into(),
        CHANNELS.into(),
        output.display().to_string(),
    ]
}

pub fn arecord_args(output: &Path) -> Vec<String> {
    vec![
        "-q".into(),
        "-f".into(),
        ALSA_FORMAT.into(),
        "-r".into(),
        SAMPLE_RATE.into(),
        "-c".into(),
        CHANNELS.into(),
        "-t".into(),
        ALSA_FILE_TYPE.into(),
        output.display().to_string(),
    ]
}

pub fn select_recorder(dirs: &[PathBuf], output: &Path) -> Option<RecorderCommand> {
    if let Some(program) = find_binary(dirs, PW_RECORD) {
        return Some(RecorderCommand {
            program,
            args: pw_record_args(output),
        });
    }
    find_binary(dirs, ARECORD).map(|program| RecorderCommand {
        program,
        args: arecord_args(output),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir_with(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        for name in names {
            std::fs::write(dir.path().join(name), "").unwrap();
        }
        let dirs = vec![dir.path().to_path_buf()];
        (dir, dirs)
    }

    #[test]
    fn builds_pipewire_command_with_mono_16khz() {
        let args = pw_record_args(Path::new("/tmp/clip.wav"));
        assert_eq!(
            args,
            ["--rate", "16000", "--channels", "1", "/tmp/clip.wav"]
        );
    }

    #[test]
    fn builds_alsa_command_with_wav_output() {
        let args = arecord_args(Path::new("/tmp/clip.wav"));
        assert_eq!(args.last().unwrap(), "/tmp/clip.wav");
        assert!(args.windows(2).any(|pair| pair == ["-r", "16000"]));
        assert!(args.windows(2).any(|pair| pair == ["-t", "wav"]));
    }

    #[test]
    fn prefers_pipewire_when_both_exist() {
        let (_guard, dirs) = dir_with(&[ARECORD, PW_RECORD]);
        let command = select_recorder(&dirs, Path::new("out.wav")).unwrap();
        assert!(command.program.ends_with(PW_RECORD));
        assert_eq!(command.args, pw_record_args(Path::new("out.wav")));
    }

    #[test]
    fn falls_back_to_arecord() {
        let (_guard, dirs) = dir_with(&[ARECORD]);
        let command = select_recorder(&dirs, Path::new("out.wav")).unwrap();
        assert!(command.program.ends_with(ARECORD));
        assert_eq!(command.args, arecord_args(Path::new("out.wav")));
    }

    #[test]
    fn reports_none_without_a_recorder() {
        let (_guard, dirs) = dir_with(&[]);
        assert!(select_recorder(&dirs, Path::new("out.wav")).is_none());
    }
}
