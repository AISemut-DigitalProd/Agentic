#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use agentic_core::files::FileTools;
use agentic_core::settings::AppPaths;
use tempfile::TempDir;

pub struct FileSandbox {
    pub dir: TempDir,
    pub tools: FileTools,
}

impl FileSandbox {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let home = dir.path().join("home");
        fs::create_dir_all(home.join("Documents")).unwrap();
        fs::create_dir_all(home.join("Downloads")).unwrap();
        let tools = FileTools::new(&AppPaths::at(&dir.path().join("app")), &home);
        Self { dir, tools }
    }

    pub fn home(&self) -> PathBuf {
        self.dir.path().join("home")
    }

    pub fn outside(&self) -> PathBuf {
        let outside = self.dir.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "top secret").unwrap();
        outside
    }
}
