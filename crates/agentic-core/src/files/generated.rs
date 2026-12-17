use std::path::Path;

use serde_json::{Value, json};

use super::snapshot::{FileStamps, snapshot};

const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "svg"];
const DATA_EXTENSIONS: [&str; 5] = ["csv", "xlsx", "xls", "json", "parquet"];
const WEB_EXTENSIONS: [&str; 7] = ["html", "htm", "css", "js", "jsx", "ts", "tsx"];
const CODE_EXTENSIONS: [&str; 2] = ["py", "sh"];

pub fn generated_since(before: &FileStamps, root: &Path) -> Vec<Value> {
    let after = snapshot(root);
    let mut files: Vec<Value> = after
        .iter()
        .filter(|(path, stamp)| before.get(*path) != Some(*stamp))
        .map(|(path, (_, size))| json!({ "path": path, "bytes": size, "kind": file_kind(path) }))
        .collect();
    files.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    files
}

fn file_kind(path: &str) -> &'static str {
    let extension = path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let extension = extension.as_str();
    if IMAGE_EXTENSIONS.contains(&extension) {
        "image"
    } else if DATA_EXTENSIONS.contains(&extension) {
        "data"
    } else if WEB_EXTENSIONS.contains(&extension) {
        "web"
    } else if CODE_EXTENSIONS.contains(&extension) {
        "code"
    } else {
        "file"
    }
}
