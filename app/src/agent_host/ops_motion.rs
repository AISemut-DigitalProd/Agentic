use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use agentic_core::checkpoint::unix_seconds;
use agentic_core::mcp::McpConfig;
use agentic_core::settings::AppPaths;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::ops::resume_chat;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const STORE_FILE: &str = "motion_projects.json";
const RENDER_EVENT: &str = "motionRender";
const PICKED_EVENT: &str = "motionFolderPicked";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionScene {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub duration_sec: f64,
    #[serde(default)]
    pub component: String,
    #[serde(default)]
    pub camera: String,
    #[serde(default)]
    pub visual: String,
    #[serde(default)]
    pub narration: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub transition: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionBrief {
    #[serde(default)]
    pub ratio: String,
    #[serde(default)]
    pub duration_sec: u32,
    #[serde(default)]
    pub fps: u32,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub palette: String,
    #[serde(default)]
    pub audio_mode: String,
    #[serde(default)]
    pub goal: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionAudio {
    #[serde(default)]
    pub voiceover: String,
    #[serde(default)]
    pub music: String,
    #[serde(default)]
    pub subtitles: bool,
    #[serde(default)]
    pub beat_sync: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionProject {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub brief: MotionBrief,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub scenes: Vec<MotionScene>,
    #[serde(default)]
    pub audio: MotionAudio,
    #[serde(default)]
    pub quality: String,
    #[serde(default)]
    pub updated_at: u64,
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "motionPage" | "motionList" => emit_page(app, None, None, None),
        "motionSave" => save_project(app, payload),
        "motionDelete" => delete_project(app, payload),
        "motionScaffold" => scaffold_project(app, payload),
        "motionRunStage" => run_stage(app, payload),
        "motionOpenInIde" => open_in_ide(app, payload),
        "motionPickFolder" => pick_folder(app, payload),
        _ => return false,
    }
    true
}

fn store_path(paths: &AppPaths) -> PathBuf {
    paths.config_dir.join(STORE_FILE)
}

fn load_projects(paths: &AppPaths) -> Vec<MotionProject> {
    fs::read_to_string(store_path(paths))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_projects(paths: &AppPaths, list: &[MotionProject]) -> Result<(), String> {
    if let Some(parent) = store_path(paths).parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    fs::write(store_path(paths), body).map_err(|e| e.to_string())
}

fn which_exists(bin: &str) -> bool {
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in path_var.split(':') {
            let full = Path::new(dir).join(bin);
            if full.is_file() {
                return true;
            }
        }
    }
    ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"]
        .iter()
        .any(|d| Path::new(d).join(bin).is_file())
}

fn probe_toolchain(paths: &AppPaths) -> Value {
    let tools = ["node", "npm", "npx", "python3", "ffmpeg", "ffprobe", "manim", "blender", "uvx"];
    let mut cli = serde_json::Map::new();
    for t in tools {
        cli.insert(t.into(), Value::Bool(which_exists(t)));
    }
    let has_whisper = which_exists("whisper-cli") || which_exists("whisper") || which_exists("whisper-cpp");
    cli.insert("whisper".into(), Value::Bool(has_whisper));

    let mcp_names: HashSet<String> = McpConfig::new(paths.mcp_file())
        .servers()
        .into_iter()
        .filter(|s| s.enabled)
        .map(|s| s.name.to_ascii_lowercase())
        .collect();
    let mcps = json!({
        "remotion": mcp_names.contains("remotion"),
        "blender": mcp_names.contains("blender"),
        "ffmpeg": mcp_names.iter().any(|n| n.contains("ffmpeg") || n.contains("video")),
        "canva": mcp_names.contains("canva"),
        "figma": mcp_names.contains("figma"),
    });

    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let skill_dirs = [home.join(".agents/skills"), home.join(".gemini/config/skills")];
    let has_skill = |name: &str| skill_dirs.iter().any(|d| d.join(name).join("SKILL.md").is_file());
    let skills = json!({
        "hyperframes": has_skill("hyperframes"),
        "remotion": has_skill("remotion-best-practices"),
        "gsap": has_skill("gsap-core"),
        "threejs": has_skill("threejs-fundamentals"),
        "manim": has_skill("manim-video"),
        "voxel": has_skill("animasi-voxel-hangat"),
        "orchestrator": has_skill("kanban-video-orchestrator"),
        "whisper": has_skill("whisper"),
    });

    json!({ "cli": cli, "mcps": mcps, "skills": skills })
}

fn emit_page(
    app: &AppHandle,
    notice: Option<String>,
    error: Option<String>,
    launched_id: Option<String>,
) {
    let paths = &app.state::<AppState>().paths;
    let mut projects = load_projects(paths);
    projects.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    emit(
        app,
        RENDER_EVENT,
        json!({
            "projects": projects,
            "toolchain": probe_toolchain(paths),
            "notice": notice,
            "error": error,
            "launchedId": launched_id,
        }),
    );
}

fn upsert_project(paths: &AppPaths, raw: &Value) -> Result<MotionProject, String> {
    let mut proj: MotionProject = serde_json::from_value(raw.clone())
        .map_err(|e| format!("Invalid motion project: {e}"))?;
    if proj.name.trim().is_empty() {
        return Err("Project name is required.".into());
    }
    if proj.id.trim().is_empty() {
        proj.id = format!("motion-{}", unix_seconds());
    }
    if proj.engine.trim().is_empty() {
        proj.engine = "hyperframes".into();
    }
    if proj.stage.trim().is_empty() {
        proj.stage = "brief".into();
    }
    if proj.brief.fps == 0 {
        proj.brief.fps = 30;
    }
    if proj.brief.duration_sec == 0 {
        proj.brief.duration_sec = 30;
    }
    if proj.brief.ratio.trim().is_empty() {
        proj.brief.ratio = "9:16".into();
    }
    if proj.quality.trim().is_empty() {
        proj.quality = "draft".into();
    }
    proj.updated_at = unix_seconds();
    let mut list = load_projects(paths);
    if let Some(existing) = list.iter_mut().find(|p| p.id == proj.id) {
        *existing = proj.clone();
    } else {
        list.push(proj.clone());
    }
    save_projects(paths, &list)?;
    Ok(proj)
}

fn save_project(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    match upsert_project(paths, &payload["project"]) {
        Ok(proj) => emit_page(app, Some(format!("Saved '{}'.", proj.name)), None, None),
        Err(err) => emit_page(app, None, Some(err), None),
    }
}

fn delete_project(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default().trim();
    let paths = &app.state::<AppState>().paths;
    let mut list = load_projects(paths);
    let before = list.len();
    list.retain(|p| p.id != id);
    if list.len() == before {
        return emit_page(app, None, Some("Motion project not found.".into()), None);
    }
    match save_projects(paths, &list) {
        Ok(()) => emit_page(app, Some("Deleted motion project.".into()), None, None),
        Err(err) => emit_page(app, None, Some(err), None),
    }
}

fn dimensions_for_ratio(ratio: &str) -> (u32, u32) {
    match ratio.trim() {
        "16:9" => (1920, 1080),
        "1:1" => (1080, 1080),
        "4:5" => (1080, 1350),
        _ => (1080, 1920),
    }
}

fn write_specs_to_folder(proj: &MotionProject) -> Result<String, String> {
    let raw = proj.folder.trim();
    if raw.is_empty() {
        return Err("Choose a project folder first to write storyboard files.".into());
    }
    let root = PathBuf::from(raw);
    if root.exists() && fs::symlink_metadata(&root).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("Refusing to write into a symlinked folder.".into());
    }
    let meta_dir = root.join("motion");
    fs::create_dir_all(&meta_dir).map_err(|e| e.to_string())?;
    let (w, h) = dimensions_for_ratio(&proj.brief.ratio);
    let fps = proj.brief.fps.max(1);
    let scenes_json: Vec<Value> = proj
        .scenes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let frames = ((s.duration_sec.max(0.5)) * f64::from(fps)).round() as u32;
            json!({
                "id": if s.id.is_empty() { format!("scene_{}", i + 1) } else { s.id.clone() },
                "title": s.title,
                "component": s.component,
                "durationSec": s.duration_sec,
                "durationInFrames": frames,
                "camera": s.camera,
                "visual": s.visual,
                "narration": s.narration,
                "caption": s.caption,
                "transition": s.transition,
            })
        })
        .collect();
    let total_frames: u32 = scenes_json
        .iter()
        .filter_map(|s| s["durationInFrames"].as_u64())
        .sum::<u64>() as u32;
    let storyboard = json!({
        "project": proj.name,
        "engine": proj.engine,
        "fps": fps,
        "width": w,
        "height": h,
        "ratio": proj.brief.ratio,
        "durationInFrames": if total_frames > 0 { total_frames } else { proj.brief.duration_sec * fps },
        "palette": proj.brief.palette,
        "style": proj.brief.style,
        "audio": proj.audio,
        "scenes": scenes_json,
    });
    fs::write(
        meta_dir.join("brief.json"),
        serde_json::to_string_pretty(&proj.brief).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(meta_dir.join("script.md"), &proj.script).map_err(|e| e.to_string())?;
    fs::write(
        meta_dir.join("storyboard.json"),
        serde_json::to_string_pretty(&storyboard).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(meta_dir.to_string_lossy().into_owned())
}

fn scaffold_project(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let proj = match upsert_project(paths, &payload["project"]) {
        Ok(p) => p,
        Err(err) => return emit_page(app, None, Some(err), None),
    };
    match write_specs_to_folder(&proj) {
        Ok(dir) => emit_page(app, Some(format!("Wrote brief.json, script.md & storyboard.json to {dir}")), None, None),
        Err(err) => emit_page(app, None, Some(err), None),
    }
}

fn skills_for_engine(engine: &str, style: &str) -> Vec<&'static str> {
    let mut skills = match engine {
        "remotion" => vec!["remotion-best-practices", "remotion-create", "remotion-markup", "remotion-captions", "remotion-render"],
        "hyperframes" => vec!["hyperframes", "hyperframes-cli"],
        "threejs" => vec!["threejs-fundamentals", "threejs-animation"],
        "manim" => vec!["manim-video"],
        "motion-canvas" => vec!["motion-design", "shot-composition"],
        "gsap-svg" => vec!["gsap-core", "gsap-timeline", "svg-animation"],
        _ => vec!["motion-design"],
    };
    let lower = style.to_ascii_lowercase();
    if lower.contains("voxel") {
        skills.push("animasi-voxel-hangat");
    }
    if lower.contains("kinetic") || lower.contains("typo") {
        skills.push("kinetic-typography");
    }
    skills.push("shot-composition");
    skills
}

fn compile_stage_prompt(proj: &MotionProject, stage: &str, user_msg: &str) -> String {
    let (w, h) = dimensions_for_ratio(&proj.brief.ratio);
    let skills = skills_for_engine(&proj.engine, &proj.brief.style);
    let folder = if proj.folder.trim().is_empty() {
        "(no folder selected yet — ask user or create specs in chat first)"
    } else {
        proj.folder.trim()
    };
    let goal = match stage {
        "brief" => "Refine the creative brief (target audience, hook, visual style, color palette, typography, audio direction, and success metric). Output concise actionable recommendations.",
        "script" => "Write a tight, engaging narration & beat-by-beat script matching the target duration (~2.5 words/sec). Save to motion/script.md if a folder is set.",
        "storyboard" => "Design a structured storyboard & scene graph strictly matching the script and target FPS/duration. For each scene specify: title, durationSec, component, camera, visual, narration, caption, and transition. Write motion/storyboard.json if a folder is set.",
        "audio" => "Plan/generate voiceover cues, background music mood, SFX hits, beat-sync timestamps, and word-level caption guidance (whisper.cpp if available).",
        "build" => "Build the runnable animation project using the selected engine strictly following motion/storyboard.json as the contract. Keep code modular, verify compilation/lint, and remember MacBook Pro M2 8GB limits (draft preview first, stop background preview servers when done).",
        "render" => "Run validation (lint/typecheck/frame checks), fix any layout/timing/console errors, render a draft preview first, then final MP4/WebM via FFmpeg with concurrency=1 for 8GB RAM. Verify output file exists and report duration/resolution/size.",
        _ => "Assist with this motion animation project.",
    };
    let scenes_block = if proj.scenes.is_empty() {
        "(No storyboard scenes defined yet)".to_string()
    } else {
        proj.scenes
            .iter()
            .enumerate()
            .map(|(i, s)| {
                format!(
                    "{}. [{}] {}s | comp: {} | cam: {} | visual: {} | VO: {} | cap: {} | trans: {}",
                    i + 1,
                    s.title,
                    s.duration_sec,
                    s.component,
                    s.camera,
                    s.visual,
                    s.narration,
                    s.caption,
                    s.transition
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut lines = vec![
        format!("[MOTION STUDIO — Stage: {} | Engine: {}]", stage.to_uppercase(), proj.engine),
        format!("Project: {}", proj.name),
        format!("Workspace folder: {folder}"),
        format!("Format: {} ({}x{} @ {}fps) · Target duration: {}s · Quality: {}", proj.brief.ratio, w, h, proj.brief.fps, proj.brief.duration_sec, proj.quality),
        format!("Style: {} · Palette: {} · Platform: {} · Audio mode: {}", proj.brief.style, proj.brief.palette, proj.brief.platform, proj.brief.audio_mode),
        format!("Brief goal: {}", proj.brief.goal),
        format!("Recommended skills to load/follow: {}", skills.join(", ")),
        format!("Stage objective: {goal}"),
        "Hardware guardrail (MacBook Pro M2 8GB): Use --concurrency=1 / draft quality first, avoid parallel headless browser renders, and stop preview servers after verification.".to_string(),
    ];
    if !proj.script.trim().is_empty() {
        lines.push(format!("Current script:\n{}", proj.script.trim()));
    }
    lines.push(format!("Current storyboard ({} scenes):\n{scenes_block}", proj.scenes.len()));
    if !user_msg.trim().is_empty() {
        lines.push(format!("User instruction:\n{}", user_msg.trim()));
    }
    lines.join("\n\n")
}

fn run_stage(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let proj = match upsert_project(paths, &payload["project"]) {
        Ok(p) => p,
        Err(err) => return emit_page(app, None, Some(err), None),
    };
    if !proj.folder.trim().is_empty() {
        let _ = write_specs_to_folder(&proj);
    }
    let stage = payload["stage"].as_str().unwrap_or(&proj.stage);
    let instruction = payload["instruction"].as_str().unwrap_or_default();
    let prompt = compile_stage_prompt(&proj, stage, instruction);
    resume_chat(app, &json!({ "text": prompt }));
    emit_page(app, Some(format!("Launched Motion {} stage in Agent.", stage)), None, Some(proj.id));
}

fn open_in_ide(app: &AppHandle, payload: &Value) {
    let folder = payload["folder"].as_str().unwrap_or_default().trim();
    if folder.is_empty() || !Path::new(folder).is_dir() {
        return emit_page(app, None, Some("Select an existing project folder first.".into()), None);
    }
    super::ops_ide_projects::handle(
        app,
        "ideOpenProject",
        &json!({ "path": folder, "name": payload["name"].as_str().unwrap_or("Motion Project"), "openFullIde": true }),
    );
}

fn pick_folder(app: &AppHandle, payload: &Value) {
    let prompt = payload["prompt"]
        .as_str()
        .unwrap_or("Choose Motion project folder")
        .replace('"', "'");
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        let res = Command::new("/usr/bin/osascript")
            .args(["-e", &format!("POSIX path of (choose folder with prompt \"{prompt}\")")])
            .output();
        #[cfg(not(target_os = "macos"))]
        let res: Result<std::process::Output, std::io::Error> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Native folder picker is only supported on macOS.",
        ));
        if let Ok(out) = res
            && out.status.success()
        {
            let path = String::from_utf8_lossy(&out.stdout).trim().trim_end_matches('/').to_string();
            if !path.is_empty() {
                emit(&app, PICKED_EVENT, json!({ "path": path }));
            }
        }
    });
}
