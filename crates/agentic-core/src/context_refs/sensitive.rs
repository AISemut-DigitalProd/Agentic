use std::path::Path;

const SENSITIVE_COMPONENTS: [&str; 9] = [
    ".ssh", ".aws", ".gnupg", ".kube", ".docker", ".env", ".netrc", ".npmrc", ".pypirc",
];
const SENSITIVE_PREFIXES: [&str; 2] = [".env.", "id_rsa"];
pub const SENSITIVE_PATH_ERROR: &str = "path is a sensitive credential file and cannot be attached";

pub fn ensure_allowed(path: &Path) -> Result<(), String> {
    let blocked = path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        SENSITIVE_COMPONENTS.contains(&name.as_ref())
            || SENSITIVE_PREFIXES
                .iter()
                .any(|prefix| name.starts_with(prefix))
    });
    if blocked {
        return Err(SENSITIVE_PATH_ERROR.to_string());
    }
    Ok(())
}
