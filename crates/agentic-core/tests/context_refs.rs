use agentic_core::context_refs::{
    ContextPorts, DiffFuture, DiffPort, MAX_EXPANDED_REFERENCES, RefKind, UrlFuture, UrlPort,
    expand_references, parse_references,
};
use std::fs;
use tempfile::TempDir;

const AMPLE_CONTEXT: usize = 100_000;

struct FakeDiff(Result<String, String>);
struct FakeUrl(Result<String, String>);

impl DiffPort for FakeDiff {
    fn diff(&self, _staged: bool) -> DiffFuture<'_> {
        let result = self.0.clone();
        Box::pin(async move { result })
    }
}

impl UrlPort for FakeUrl {
    fn fetch(&self, _url: &str) -> UrlFuture<'_> {
        let result = self.0.clone();
        Box::pin(async move { result })
    }
}

fn ports<'a>(diff: &'a FakeDiff, url: &'a FakeUrl) -> ContextPorts<'a> {
    ContextPorts { diff, url }
}

fn default_ports() -> (FakeDiff, FakeUrl) {
    (
        FakeDiff(Ok("+added line".to_string())),
        FakeUrl(Ok("page body".to_string())),
    )
}

#[test]
fn parses_kinds_and_strips_trailing_punctuation() {
    let found = parse_references("see @file:src/a.rs, @folder:src. and @url:https://x.io/p! @diff");
    let kinds: Vec<RefKind> = found.iter().map(|reference| reference.kind).collect();
    assert_eq!(
        kinds,
        vec![RefKind::File, RefKind::Folder, RefKind::Url, RefKind::Diff]
    );
    assert_eq!(found[0].value, "src/a.rs");
    assert_eq!(found[1].value, "src");
    assert_eq!(found[2].value, "https://x.io/p");
}

#[test]
fn parses_line_ranges_quotes_and_ignores_embedded_at() {
    let found = parse_references("a@file:no.rs @file:\"my doc.md\":2-3 @file:x.py:7 (@file:y.py)");
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].value, "my doc.md");
    assert_eq!(found[0].line_range, Some((2, 3)));
    assert_eq!(found[1].line_range, Some((7, 7)));
    assert_eq!(found[2].value, "y.py");
}

#[tokio::test]
async fn expands_file_with_language_fence_and_range() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.py"), "one\ntwo\nthree\n").unwrap();
    let (diff, url) = default_ports();
    let full = expand_references(
        "read @file:a.py",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert!(full.message.contains("--- Attached Context ---"));
    assert!(full.message.contains("```python\none\ntwo\nthree\n```"));
    assert_eq!(full.expanded, 1);
    let ranged = expand_references(
        "@file:a.py:2-2",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert!(ranged.message.contains("```python\ntwo\n```"));
}

#[tokio::test]
async fn folder_lists_visible_entries_only() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("pkg")).unwrap();
    fs::write(dir.path().join("pkg/lib.rs"), "x").unwrap();
    fs::write(dir.path().join("pkg/.hidden"), "x").unwrap();
    let (diff, url) = default_ports();
    let result = expand_references(
        "@folder:pkg",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert!(result.message.contains("- lib.rs"));
    assert!(!result.message.contains(".hidden"));
}

#[tokio::test]
async fn diff_and_url_use_ports() {
    let dir = TempDir::new().unwrap();
    let (diff, url) = default_ports();
    let result = expand_references(
        "@diff @staged @url:https://x.io",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert!(result.message.contains("```diff\n+added line\n```"));
    assert!(result.message.contains("git diff --staged"));
    assert!(result.message.contains("page body"));
    assert_eq!(result.expanded, 3);
}

#[tokio::test]
async fn failures_become_warnings() {
    let dir = TempDir::new().unwrap();
    let diff = FakeDiff(Err("git command failed".to_string()));
    let url = FakeUrl(Ok("   ".to_string()));
    let result = expand_references(
        "@file:missing.rs @diff @url:https://x.io @file:../escape.txt",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert_eq!(result.expanded, 0);
    assert!(result.message.contains("--- Context Warnings ---"));
    assert!(result.warnings.iter().any(|w| w.contains("file not found")));
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("git command failed"))
    );
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("no content extracted"))
    );
    assert!(result.warnings.len() >= 4);
}

#[tokio::test]
async fn sensitive_paths_are_refused() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(".netrc"), "machine x").unwrap();
    let (diff, url) = default_ports();
    let result = expand_references(
        "@file:.netrc",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert_eq!(result.expanded, 0);
    assert!(result.warnings[0].contains("sensitive"));
}

#[tokio::test]
async fn binary_files_are_not_inlined() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("blob.bin"), [0u8, 1, 2, 255]).unwrap();
    let (diff, url) = default_ports();
    let result = expand_references(
        "@file:blob.bin",
        dir.path(),
        AMPLE_CONTEXT,
        &ports(&diff, &url),
    )
    .await;
    assert!(result.message.contains("binary file, not inlined"));
}

#[tokio::test]
async fn hard_limit_blocks_and_reference_cap_warns() {
    let dir = TempDir::new().unwrap();
    let (diff, url) = (FakeDiff(Ok("d".repeat(400))), FakeUrl(Ok("u".to_string())));
    let blocked = expand_references("@diff", dir.path(), 100, &ports(&diff, &url)).await;
    assert!(blocked.blocked);
    assert!(blocked.message.starts_with("@diff"));
    assert!(!blocked.message.contains("Attached Context"));
    let many = "@diff ".repeat(MAX_EXPANDED_REFERENCES + 2);
    let capped = expand_references(&many, dir.path(), AMPLE_CONTEXT, &ports(&diff, &url)).await;
    assert!(capped.warnings.iter().any(|w| w.contains("not expanded")));
    assert_eq!(capped.expanded, MAX_EXPANDED_REFERENCES);
}
