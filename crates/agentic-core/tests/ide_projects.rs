use agentic_core::ide::{
    ProjectStore, ProjectTemplate, create_folder_exclusive, create_project_on_disk,
    search_in_workspace,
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
