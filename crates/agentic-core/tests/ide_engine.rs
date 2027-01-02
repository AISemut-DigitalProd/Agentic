use agentic_core::ide::{
    build_autofix_prompt, build_fim_prompt, build_inline_prompt, compute_line_diff,
    detect_language, list_tree, read_file_text, run_diagnostics, safe_resolve, strip_code_fences,
    write_file_text,
};
use tempfile::tempdir;

#[test]
fn ide_fs_diff_and_diagnostics_work() {
    let dir = tempdir().unwrap();
    let ws = dir.path();
    write_file_text(ws, "src/app.js", "const x = 1;\nconsole.log(x);\n").unwrap();
    write_file_text(ws, "broken.py", "def bad(:\n    pass\n").unwrap();
    assert!(safe_resolve(ws, "../etc/passwd").is_err());

    let tree = list_tree(ws, 100);
    assert!(tree.iter().any(|n| n.path == "src/app.js"));
    assert_eq!(detect_language("src/app.js"), "javascript");

    let file = read_file_text(ws, "src/app.js").unwrap();
    assert_eq!(file.lines, 2);

    let diff = compute_line_diff("a\nb\nc\n", "a\nb2\nc\nd\n");
    assert_eq!(diff.removed, 1);
    assert_eq!(diff.added, 2);
    assert_eq!(diff.unchanged, 2);

    let js_ok = run_diagnostics(ws, Some("src/app.js"));
    assert!(js_ok.ok);
    let py_err = run_diagnostics(ws, Some("broken.py"));
    assert!(!py_err.ok);
    assert!(!py_err.items.is_empty());

    let (sys, usr) = build_fim_prompt("src/app.js", "const a = ", ";\n");
    assert!(sys.contains("FIM"));
    assert!(usr.contains("<CURSOR>"));
    let (_, inl) = build_inline_prompt("src/app.js", "rename x to y", &file.content, None);
    assert!(inl.contains("rename x to y"));
    let (_, af) = build_autofix_prompt("broken.py", "def bad(:\n", &py_err.items);
    assert!(af.contains("broken.py"));
    assert_eq!(strip_code_fences("```js\nconst y = 2;\n```"), "const y = 2;");
    assert_eq!(
        strip_code_fences("Here is the fix:\n```js\nconst z = 3;\n```\nDone!"),
        "const z = 3;"
    );
}

#[test]
fn workspace_syntax_check_catches_json_html_jsx_and_passes_clean_react() {
    use agentic_core::ide::run_workspace_syntax_check;
    let dir = tempdir().unwrap();
    let ws = dir.path();

    // Bad JSON, missing HTML script ref, unbalanced JSX brace
    write_file_text(ws, "package.json", "{ \"name\": \"demo\", }").unwrap();
    write_file_text(ws, "index.html", "<html><script src=\"missing.js\"></script></html>").unwrap();
    write_file_text(ws, "src/App.jsx", "export function App() {\n  return (<p>Don't break</p>;\n}\n").unwrap();
    let bad = run_workspace_syntax_check(ws);
    assert!(!bad.ok);
    assert!(bad.items.iter().any(|d| d.file == "package.json"));
    assert!(bad.items.iter().any(|d| d.file == "index.html"));
    assert!(bad.items.iter().any(|d| d.file == "src/App.jsx"));

    // Fix all 3 -> passes cleanly
    write_file_text(ws, "package.json", "{ \"name\": \"demo\" }").unwrap();
    write_file_text(ws, "index.html", "<html><script type=\"module\" src=\"src/main.jsx\"></script></html>").unwrap();
    write_file_text(ws, "src/main.jsx", "export const ok = true;\n").unwrap();
    write_file_text(ws, "src/App.jsx", "export function App() {\n  return <p>Don't break</p>;\n}\n").unwrap();
    let good = run_workspace_syntax_check(ws);
    assert!(good.ok, "Expected clean pass, got: {:?}", good.items);
}

#[test]
fn create_and_rename_never_replace_a_file() {
    use agentic_core::ide::{create_file_exclusive, rename_file_exclusive};
    let dir = tempdir().unwrap();
    let ws = dir.path();
    write_file_text(ws, "a", "original").unwrap();
    write_file_text(ws, "b", "other").unwrap();
    assert!(create_file_exclusive(ws, "a").is_err());
    assert!(rename_file_exclusive(ws, "a", "b").is_err());
    assert_eq!(read_file_text(ws, "b").unwrap().content, "other");
    rename_file_exclusive(ws, "a", "nested/c").unwrap();
    assert!(!ws.join("a").exists());
    assert_eq!(read_file_text(ws, "nested/c").unwrap().content, "original");
    create_file_exclusive(ws, "a").unwrap();
    #[cfg(unix)]
    {
        let outside = tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), ws.join("linked")).unwrap();
        assert!(create_file_exclusive(ws, "linked/sub/new").is_err());
        assert!(!outside.path().join("sub").exists());
    }
}
