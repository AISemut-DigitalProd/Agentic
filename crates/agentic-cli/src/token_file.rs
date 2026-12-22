use std::path::Path;

pub const EMPTY_TOKEN_FILE: &str = "token file is empty";
pub const MISSING_TOKEN: &str =
    "set AGENTIC_API_TOKEN or pass --token-file before running agentic serve";

pub fn read_token_file(path: &Path) -> Result<String, String> {
    let contents = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read token file {}: {error}", path.display()))?;
    let token = contents.trim();
    if token.is_empty() {
        return Err(EMPTY_TOKEN_FILE.to_string());
    }
    Ok(token.to_string())
}

pub fn resolve_token(
    token_file: Option<&str>,
    env_value: Option<String>,
) -> Result<String, String> {
    if let Some(path) = token_file {
        return read_token_file(Path::new(path));
    }
    env_value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| MISSING_TOKEN.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const FAKE_TOKEN: &str = "fake-token-value";

    fn token_file_with(contents: &str) -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(contents.as_bytes()).unwrap();
        file
    }

    #[test]
    fn reads_and_trims_file() {
        let file = token_file_with(&format!("{FAKE_TOKEN}\n"));
        assert_eq!(read_token_file(file.path()), Ok(FAKE_TOKEN.to_string()));
    }

    #[test]
    fn rejects_empty_and_missing_file() {
        let empty = token_file_with("  \n");
        assert_eq!(
            read_token_file(empty.path()),
            Err(EMPTY_TOKEN_FILE.to_string())
        );
        assert!(read_token_file(Path::new("/nonexistent/agentic-token")).is_err());
    }

    #[test]
    fn file_wins_over_environment() {
        let file = token_file_with(FAKE_TOKEN);
        let path = file.path().to_str().unwrap();
        let resolved = resolve_token(Some(path), Some("env-value".into()));
        assert_eq!(resolved, Ok(FAKE_TOKEN.to_string()));
    }

    #[test]
    fn falls_back_to_environment() {
        assert_eq!(
            resolve_token(None, Some(FAKE_TOKEN.into())),
            Ok(FAKE_TOKEN.to_string())
        );
        assert_eq!(
            resolve_token(None, Some(String::new())),
            Err(MISSING_TOKEN.to_string())
        );
        assert_eq!(resolve_token(None, None), Err(MISSING_TOKEN.to_string()));
    }
}
