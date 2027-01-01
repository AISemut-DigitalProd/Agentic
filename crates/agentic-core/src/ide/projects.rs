use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::checkpoint::unix_seconds;
use crate::settings::write_private;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub template: String,
    pub created_at: u64,
    pub last_opened_at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTemplate {
    Blank,
    WebHtml,
    NodeJs,
    Python,
    RustCargo,
}

impl ProjectTemplate {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "web" | "html" | "web-html" | "website" => Self::WebHtml,
            "node" | "nodejs" | "js" | "javascript" | "ts" => Self::NodeJs,
            "python" | "py" => Self::Python,
            "rust" | "cargo" | "rs" => Self::RustCargo,
            _ => Self::Blank,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Blank => "blank",
            Self::WebHtml => "web",
            Self::NodeJs => "node",
            Self::Python => "python",
            Self::RustCargo => "rust",
        }
    }

    pub fn starter_entry(self) -> &'static str {
        match self {
            Self::Blank => "README.md",
            Self::WebHtml => "index.html",
            Self::NodeJs => "index.js",
            Self::Python => "main.py",
            Self::RustCargo => "src/main.rs",
        }
    }
}

pub fn sanitize_project_slug(name: &str) -> Result<String, String> {
    let slug: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c.is_whitespace() {
                '-'
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches(['-', '_', '.'])
        .to_string();
    if slug.is_empty() || slug == "." || slug == ".." {
        return Err("Invalid project name.".into());
    }
    Ok(slug)
}

pub fn create_project_on_disk(
    parent_dir: &Path,
    name: &str,
    template_raw: &str,
) -> Result<(PathBuf, ProjectTemplate), String> {
    let slug = sanitize_project_slug(name)?;
    let template = ProjectTemplate::parse(template_raw);
    fs::create_dir_all(parent_dir).map_err(|e| format!("Cannot create parent directory: {e}"))?;
    let project_dir = parent_dir.join(&slug);
    if project_dir.exists() {
        return Err(format!("Project folder already exists: {}", project_dir.display()));
    }
    fs::create_dir_all(&project_dir).map_err(|e| format!("Cannot create project directory: {e}"))?;
    write_template_files(&project_dir, name.trim(), &slug, template)?;
    Ok((project_dir, template))
}

fn write_template_files(
    dir: &Path,
    title: &str,
    slug: &str,
    template: ProjectTemplate,
) -> Result<(), String> {
    let readme = format!("# {title}\n\nCreated with MochiAgent IDE.\n");
    write_rel(dir, "README.md", &readme)?;
    write_rel(dir, ".gitignore", "node_modules/\ntarget/\n__pycache__/\n.DS_Store\n")?;
    match template {
        ProjectTemplate::Blank => {}
        ProjectTemplate::WebHtml => {
            let html = format!(
                "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title}</title>\n  <link rel=\"stylesheet\" href=\"style.css\" />\n</head>\n<body>\n  <main class=\"card\">\n    <h1>{title}</h1>\n    <p>Edit <code>index.html</code>, <code>style.css</code>, and <code>app.js</code> in MochiAgent Full IDE.</p>\n    <button id=\"pingBtn\">Test Interaction</button>\n    <p id=\"status\"></p>\n  </main>\n  <script src=\"app.js\"></script>\n</body>\n</html>\n"
            );
            let css = "*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;font-family:system-ui,-apple-system,sans-serif;background:#0d1117;color:#e6edf3}.card{max-width:520px;padding:32px;border-radius:16px;background:#161b22;border:1px solid #30363d}button{margin-top:12px;padding:9px 16px;border:0;border-radius:8px;background:#f59e0b;color:#111;font-weight:600;cursor:pointer}\n";
            let js = "document.getElementById('pingBtn')?.addEventListener('click', () => {\n  document.getElementById('status').textContent = 'Ready at ' + new Date().toLocaleTimeString();\n});\n";
            write_rel(dir, "index.html", &html)?;
            write_rel(dir, "style.css", css)?;
            write_rel(dir, "app.js", js)?;
        }
        ProjectTemplate::NodeJs => {
            let pkg = format!(
                "{{\n  \"name\": \"{slug}\",\n  \"version\": \"0.1.0\",\n  \"type\": \"module\",\n  \"scripts\": {{\n    \"start\": \"node index.js\"\n  }}\n}}\n"
            );
            let entry = format!("console.log('Hello from {title}!');\n");
            write_rel(dir, "package.json", &pkg)?;
            write_rel(dir, "index.js", &entry)?;
        }
        ProjectTemplate::Python => {
            let main = format!("def main():\n    print(\"Hello from {title}!\")\n\n\nif __name__ == \"__main__\":\n    main()\n");
            write_rel(dir, "main.py", &main)?;
        }
        ProjectTemplate::RustCargo => {
            let pkg_name = slug.to_ascii_lowercase().replace('-', "_");
            let cargo = format!(
                "[package]\nname = \"{pkg_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n"
            );
            let main = format!("fn main() {{\n    println!(\"Hello from {title}!\");\n}}\n");
            write_rel(dir, "Cargo.toml", &cargo)?;
            write_rel(dir, "src/main.rs", &main)?;
        }
    }
    Ok(())
}

fn write_rel(dir: &Path, rel: &str, content: &str) -> Result<(), String> {
    let dst = dir.join(rel);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    fs::write(&dst, content).map_err(|e| format!("Failed writing {rel}: {e}"))
}

#[derive(Debug, Clone)]
pub struct ProjectStore {
    file: PathBuf,
}

impl ProjectStore {
    pub fn at(file: PathBuf) -> Self {
        Self { file }
    }

    pub fn list(&self) -> Vec<ProjectEntry> {
        let Ok(raw) = fs::read_to_string(&self.file) else {
            return Vec::new();
        };
        let mut items: Vec<ProjectEntry> = serde_json::from_str(&raw).unwrap_or_default();
        items.sort_by_key(|p| std::cmp::Reverse(p.last_opened_at));
        items
    }

    pub fn save_all(&self, items: &[ProjectEntry]) -> Result<(), String> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
        write_private(&self.file, &body).map_err(|e| e.to_string())
    }

    pub fn upsert(&self, name: &str, path: &Path, template: &str) -> Result<ProjectEntry, String> {
        let path_str = path.to_string_lossy().into_owned();
        let now = unix_seconds();
        let mut items = self.list();
        if let Some(existing) = items.iter_mut().find(|p| p.path == path_str) {
            if !name.trim().is_empty() {
                existing.name = name.trim().to_string();
            }
            existing.last_opened_at = now;
            let saved = existing.clone();
            self.save_all(&items)?;
            return Ok(saved);
        }
        let id = format!("proj-{now}-{}", items.len() + 1);
        let display = if name.trim().is_empty() {
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Project")
                .to_string()
        } else {
            name.trim().to_string()
        };
        let entry = ProjectEntry {
            id,
            name: display,
            path: path_str,
            template: ProjectTemplate::parse(template).id().to_string(),
            created_at: now,
            last_opened_at: now,
        };
        items.insert(0, entry.clone());
        self.save_all(&items)?;
        Ok(entry)
    }

    pub fn get(&self, id: &str) -> Option<ProjectEntry> {
        self.list().into_iter().find(|p| p.id == id)
    }

    pub fn remove(&self, id: &str) -> Result<bool, String> {
        let mut items = self.list();
        let before = items.len();
        items.retain(|p| p.id != id);
        if items.len() == before {
            return Ok(false);
        }
        self.save_all(&items)?;
        Ok(true)
    }
}

pub fn safe_delete_project_dir(
    path: &Path,
    home_dir: Option<&Path>,
    data_dir: Option<&Path>,
) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("Empty project path.".into());
    }
    let meta = fs::symlink_metadata(path).map_err(|e| format!("Cannot inspect folder: {e}"))?;
    if meta.file_type().is_symlink() {
        return Err("Refusing to delete a symlinked project folder.".into());
    }
    if !meta.is_dir() {
        return Err("Project path is not a directory.".into());
    }
    let canonical = fs::canonicalize(path).map_err(|e| format!("Cannot resolve folder: {e}"))?;
    let comp_count = canonical.components().count();
    let in_temp = fs::canonicalize(std::env::temp_dir())
        .ok()
        .is_some_and(|tmp| canonical.starts_with(&tmp) && canonical != tmp);
    if !in_temp && comp_count < 4 {
        return Err(format!("Refusing to delete protected path: {}", canonical.display()));
    }
    const FORBIDDEN: [&str; 8] = [
        "/", "/Users", "/System", "/Applications", "/Library", "/bin", "/usr", "/var",
    ];
    if FORBIDDEN.iter().any(|f| canonical == Path::new(f)) {
        return Err(format!("Refusing to delete system path: {}", canonical.display()));
    }
    if let Some(home) = home_dir.and_then(|h| fs::canonicalize(h).ok())
        && (canonical == home || home.starts_with(&canonical))
    {
        return Err("Refusing to delete home directory or its parent.".into());
    }
    if let Some(data) = data_dir.and_then(|d| fs::canonicalize(d).ok())
        && (canonical == data || data.starts_with(&canonical))
    {
        return Err("Refusing to delete MochiAgent data directory.".into());
    }
    fs::remove_dir_all(&canonical).map_err(|e| format!("Failed to delete folder: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_delete_blocks_protected_and_deletes_real_project() {
        let home = std::env::temp_dir().join(format!("mochi_del_home_{}", std::process::id()));
        let data = home.join("data");
        let proj = data.join("projects").join("demo-app");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&proj).unwrap();
        fs::write(proj.join("README.md"), "hi").unwrap();

        assert!(safe_delete_project_dir(Path::new("/"), Some(&home), Some(&data)).is_err());
        assert!(safe_delete_project_dir(&home, Some(&home), Some(&data)).is_err());
        assert!(safe_delete_project_dir(&data, Some(&home), Some(&data)).is_err());

        safe_delete_project_dir(&proj, Some(&home), Some(&data)).unwrap();
        assert!(!proj.exists());
        let _ = fs::remove_dir_all(&home);
    }
}
