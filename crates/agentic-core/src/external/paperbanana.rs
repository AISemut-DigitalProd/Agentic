use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::capture::{Captured, cap_output, run_captured};
use super::paperbanana_request::PaperBananaRequest;
use crate::settings::write_private;

pub const PAPERBANANA_INSTALL_HINT: &str = "PaperBanana repo is not installed locally. To enable image-gen PNG candidates: git clone https://github.com/dwzhu-pku/PaperBanana.git ~/PaperBanana && cd ~/PaperBanana && uv venv && uv pip install -r requirements.txt (set OPENROUTER_API_KEY or GOOGLE_API_KEY). Falling back to the built-in 5-stage PaperBanana vector SVG pipeline via render_html.";
const DIR_ENV: &str = "PAPERBANANA_DIR";
const REPO_DIR: &str = "PaperBanana";
const HOME_REPOS: [&str; 3] = [
    "PaperBanana",
    "Documents/Coding/PaperBanana",
    "Documents/Coding/Pribadi/PaperBanana",
];
const SYSTEM_PYTHON: &str = "python3";
const MIN_TIMEOUT_SECS: u64 = 15;
const MAX_TIMEOUT_SECS: u64 = 600;
const POLL: Duration = Duration::from_millis(50);
const PNG_EXTENSION: &str = "png";
const NO_PNG: &str = "PaperBanana finished but produced no PNG candidates.";

pub fn paperbanana_roots(home: &Path, data_dir: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = env::var_os(DIR_ENV)
        .map(PathBuf::from)
        .into_iter()
        .collect();
    roots.extend(HOME_REPOS.iter().map(|dir| home.join(dir)));
    roots.push(data_dir.join(REPO_DIR));
    roots
}

pub fn find_paperbanana_root(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .find(|root| runner_script(root).is_file())
        .cloned()
}

pub fn run_paperbanana_with_root(
    root: Option<&Path>,
    request: &PaperBananaRequest,
    out_path: &Path,
    timeout_secs: u64,
) -> Result<Vec<PathBuf>, String> {
    request.validate()?;
    let root = root.filter(|root| runner_script(root).is_file());
    let root = root.ok_or_else(|| PAPERBANANA_INSTALL_HINT.to_string())?;
    if let Some(parent) = out_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create {}: {error}", parent.display()))?;
    }
    let temp = content_file(out_path);
    write_private(&temp, &request.content)
        .map_err(|error| format!("Failed to write the PaperBanana content file: {error}"))?;
    let python = python_for(root);
    let timeout = Duration::from_secs(timeout_secs.clamp(MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS));
    let run = run_captured(
        command(root, &python, &temp, request, out_path),
        timeout,
        POLL,
    );
    let _ = fs::remove_file(&temp);
    let run = run.map_err(|error| {
        format!(
            "Failed to launch PaperBanana with {}: {error}",
            python.display()
        )
    })?;
    finish(run, root, out_path, timeout)
}

fn finish(
    run: Captured,
    root: &Path,
    out_path: &Path,
    timeout: Duration,
) -> Result<Vec<PathBuf>, String> {
    if run.timed_out {
        return Err(format!(
            "PaperBanana timed out after {}s. Reduce the methodology size or critic rounds.",
            timeout.as_secs()
        ));
    }
    let detail = cap_output(run.merged());
    let with_detail = |head: String| {
        if detail.is_empty() {
            head
        } else {
            format!("{head}\n{detail}")
        }
    };
    if run.code != Some(0) {
        return Err(with_detail(format!(
            "PaperBanana exited with status {}.",
            run.status_label()
        )));
    }
    let pngs = collect_generated_pngs(&run.stdout, root, out_path);
    if pngs.is_empty() {
        return Err(with_detail(NO_PNG.to_string()));
    }
    Ok(pngs)
}

fn command(
    root: &Path,
    python: &Path,
    temp: &Path,
    request: &PaperBananaRequest,
    out_path: &Path,
) -> Command {
    let mut command = Command::new(python);
    command
        .arg(runner_script(root))
        .arg("--content-file")
        .arg(temp)
        .arg("--caption")
        .arg(request.caption.trim())
        .arg("--task")
        .arg(request.task.trim())
        .arg("--output")
        .arg(out_path)
        .arg("--aspect-ratio")
        .arg(request.aspect_ratio.trim())
        .arg("--max-critic-rounds")
        .arg(request.max_critic_rounds.to_string())
        .arg("--num-candidates")
        .arg(request.num_candidates.to_string())
        .arg("--exp-mode")
        .arg(request.exp_mode.trim())
        .current_dir(root);
    command
}

fn collect_generated_pngs(stdout: &str, root: &Path, out_path: &Path) -> Vec<PathBuf> {
    let printed = stdout
        .lines()
        .map(|line| line.trim().trim_matches(|c| c == '"' || c == '\''))
        .filter(|line| is_png(Path::new(line)))
        .map(|line| match Path::new(line) {
            path if path.is_absolute() => path.to_path_buf(),
            path => root.join(path),
        });
    let expected = is_png(out_path).then(|| out_path.to_path_buf());
    let mut found: Vec<PathBuf> = Vec::new();
    for candidate in printed.chain(expected) {
        if candidate.is_file() && !found.contains(&candidate) {
            found.push(candidate);
        }
    }
    found
}

fn is_png(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(PNG_EXTENSION))
}

fn runner_script(root: &Path) -> PathBuf {
    root.join("skill").join("run.py")
}

fn python_for(root: &Path) -> PathBuf {
    let venv = root.join(".venv").join("bin").join("python");
    if venv.is_file() {
        venv
    } else {
        PathBuf::from(SYSTEM_PYTHON)
    }
}

fn content_file(out_path: &Path) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    out_path.with_file_name(format!(
        ".paperbanana-content-{}-{nonce}.txt",
        std::process::id()
    ))
}
