use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

const TEMP_PREFIX: &str = ".";
const TEMP_SUFFIX: &str = ".agentic-tmp";

pub fn write_atomically(target: &Path, contents: &[u8]) -> io::Result<()> {
    let temp = temp_path_for(target);
    let written = write_temp(&temp, target, contents).and_then(|()| fs::rename(&temp, target));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

fn write_temp(temp: &Path, target: &Path, contents: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(temp)?;
    file.write_all(contents)?;
    file.sync_all()?;
    if let Ok(existing) = fs::metadata(target) {
        fs::set_permissions(temp, existing.permissions())?;
    }
    Ok(())
}

fn temp_path_for(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp_name = format!("{TEMP_PREFIX}{name}.{}{TEMP_SUFFIX}", process::id());
    target.with_file_name(temp_name)
}
