use std::path::PathBuf;

use super::detect::find_binary;

pub const PLAYER_PROGRAMS: [&str; 3] = ["pw-play", "paplay", "aplay"];

pub fn find_player(dirs: &[PathBuf]) -> Option<PathBuf> {
    PLAYER_PROGRAMS
        .iter()
        .find_map(|name| find_binary(dirs, name))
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
    fn prefers_pipewire_player() {
        let (_guard, dirs) = dir_with(&["aplay", "paplay", "pw-play"]);
        let found = find_player(&dirs).unwrap();
        assert!(found.ends_with("pw-play"));
    }

    #[test]
    fn falls_back_to_pulse_then_alsa() {
        let (_guard, dirs) = dir_with(&["aplay", "paplay"]);
        assert!(find_player(&dirs).unwrap().ends_with("paplay"));
        let (_alsa_guard, alsa_dirs) = dir_with(&["aplay"]);
        assert!(find_player(&alsa_dirs).unwrap().ends_with("aplay"));
    }

    #[test]
    fn reports_none_without_any_player() {
        let (_guard, dirs) = dir_with(&[]);
        assert!(find_player(&dirs).is_none());
    }
}
