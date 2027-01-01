use agentic_core::ide::{
    ProjectStore, ProjectTemplate, create_folder_exclusive, create_project_on_disk,
    git_commit_all, git_file_diff_mode, git_init_repo, git_stage_file, git_status_summary,
    git_unstage_file, search_in_workspace,
};
use tempfile::tempdir;

#[test]
fn creates_web_and_rust_projects_and_persists_store() {
    let dir = tempdir().unwrap();
    let (web_path, tpl) = create_project_on_disk(dir.path(), "My Web App", "web").unwrap();
    assert_eq!(tpl, ProjectTemplate::WebHtml);
    assert!(web_path.join("index.html").is_file());
    assert!(web_path.join("style.css").is_file());
    assert!(web_path.join("app.js").is_file());

    let (rs_path, rs_tpl) = create_project_on_disk(dir.path(), "Demo Rust", "rust").unwrap();
    assert_eq!(rs_tpl, ProjectTemplate::RustCargo);
    assert!(rs_path.join("Cargo.toml").is_file());
    assert!(rs_path.join("src/main.rs").is_file());

    let store = ProjectStore::at(dir.path().join("projects.json"));
    let p1 = store.upsert("My Web App", &web_path, "web").unwrap();
    store.upsert("Demo Rust", &rs_path, "rust").unwrap();
    assert_eq!(store.list().len(), 2);
    assert!(store.remove(&p1.id).unwrap());
    assert_eq!(store.list().len(), 1);
}

#[test]
fn creates_folders_and_searches_workspace_files() {
    let dir = tempdir().unwrap();
    let (proj, _) = create_project_on_disk(dir.path(), "Search Demo", "web").unwrap();
    create_folder_exclusive(&proj, "assets/icons").unwrap();
    assert!(proj.join("assets/icons").is_dir());
    let hits = search_in_workspace(&proj, "pingBtn", 20);
    assert!(hits.len() >= 2, "expected hits in index.html & app.js, got {hits:?}");
}

#[test]
fn git_init_stage_diff_commit_and_graph_flow() {
    let dir = tempdir().unwrap();
    let (proj, _) = create_project_on_disk(dir.path(), "Git Demo", "web").unwrap();

    // Before init
    assert!(!git_status_summary(&proj).is_repo);

    // Init creates repo & .gitignore even before first commit
    git_init_repo(&proj).unwrap();
    assert!(proj.join(".gitignore").is_file());
    let s1 = git_status_summary(&proj);
    assert!(s1.is_repo);
    assert!(!s1.has_commits);
    assert!(!s1.unstaged_files.is_empty());

    // Untracked diff works
    let diff = git_file_diff_mode(&proj, "index.html", false).unwrap();
    assert!(diff.contains("+"), "expected added lines in untracked diff");

    // Stage & unstage
    git_stage_file(&proj, "index.html").unwrap();
    let s2 = git_status_summary(&proj);
    assert!(s2.staged_files.iter().any(|f| f.path == "index.html"));
    git_unstage_file(&proj, "index.html").unwrap();
    let s3 = git_status_summary(&proj);
    assert!(!s3.staged_files.iter().any(|f| f.path == "index.html"));

    // Configure local git identity for test commit
    for (k, v) in [("user.name", "Test User"), ("user.email", "test@example.com")] {
        let out = std::process::Command::new("git")
            .args(["config", k, v])
            .current_dir(&proj)
            .output()
            .unwrap();
        assert!(out.status.success());
    }

    // Commit & verify graph
    git_commit_all(&proj, "feat: initial web app").unwrap();
    let s4 = git_status_summary(&proj);
    assert!(s4.has_commits);
    assert!(s4.unstaged_files.is_empty());
    assert!(s4.staged_files.is_empty());
    assert_eq!(s4.commits.len(), 1);
    assert_eq!(s4.commits[0].subject, "feat: initial web app");
    assert!(s4.commits[0].is_head);
}
