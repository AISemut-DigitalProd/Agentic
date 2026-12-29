use std::path::Path;

use agentic_core::settings::AppPaths;

use super::spec::SandboxSpec;

pub const APP_DIR_EXPOSED: &str =
    "Refusing to expose the application data directory to sandboxed code.";

pub fn exposes_app_dirs(spec: &SandboxSpec, app: &AppPaths) -> bool {
    let protected = [&app.data_dir, &app.config_dir];
    let binds =
        std::iter::once(&spec.work_dir).chain(spec.read_only.iter().map(|mount| &mount.host));
    binds
        .map(|bind| resolve(bind))
        .any(|bind| protected.iter().any(|dir| resolve(dir).starts_with(&bind)))
}

fn resolve(path: &Path) -> std::path::PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec_for(work_dir: &Path) -> SandboxSpec {
        SandboxSpec::new(vec!["true".into()], work_dir.to_path_buf(), 1)
    }

    #[test]
    fn app_subdirectories_may_be_bound() {
        let root = tempfile::tempdir().unwrap();
        let app = AppPaths::at(root.path());
        let workspace = app.workspace_dir();
        std::fs::create_dir_all(&workspace).unwrap();
        assert!(!exposes_app_dirs(&spec_for(&workspace), &app));
    }

    #[test]
    fn data_dir_and_its_ancestors_are_refused() {
        let root = tempfile::tempdir().unwrap();
        let app = AppPaths::at(root.path());
        std::fs::create_dir_all(&app.data_dir).unwrap();
        assert!(exposes_app_dirs(&spec_for(&app.data_dir), &app));
        assert!(exposes_app_dirs(&spec_for(root.path()), &app));
    }

    #[test]
    fn read_only_mount_of_home_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let app = AppPaths::at(root.path());
        std::fs::create_dir_all(&app.config_dir).unwrap();
        let work = tempfile::tempdir().unwrap();
        let spec = spec_for(work.path()).with_mount(root.path().to_path_buf(), "/home");
        assert!(exposes_app_dirs(&spec, &app));
    }
}
