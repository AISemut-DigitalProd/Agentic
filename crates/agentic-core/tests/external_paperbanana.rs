#[path = "support/fake_cli.rs"]
mod fake_cli;

use std::fs;

use agentic_core::approval::consent_spec;
use agentic_core::external::{
    PAPERBANANA_INSTALL_HINT, PaperBananaRequest, find_paperbanana_root, paperbanana_roots,
    run_paperbanana_with_root, wrap_png_gallery_html,
};
use std::path::Path;

use fake_cli::script;
use serde_json::json;
use tempfile::TempDir;

fn fake_paperbanana(root: &Path) {
    script(root, "skill/run.py", "exit 0");
    script(
        root,
        ".venv/bin/python",
        "while [ $# -gt 0 ]; do if [ \"$1\" = --output ]; then out=$2; fi; shift; done\nprintf 'PNGDATA' > \"$out\"\necho \"$out\"",
    );
}

fn request() -> PaperBananaRequest {
    PaperBananaRequest::from_action(
        &json!({"content": "encoder -> decoder", "caption": "Figure 1 <a>"}),
    )
}

#[test]
fn requests_default_clamp_and_validate() {
    let defaults = PaperBananaRequest::from_action(
        &json!({"content": "c", "caption": "k", "num_candidates": 9}),
    );
    assert_eq!(
        (defaults.task.as_str(), defaults.aspect_ratio.as_str()),
        ("diagram", "16:9")
    );
    assert_eq!(
        (defaults.max_critic_rounds, defaults.num_candidates),
        (2, 4)
    );
    assert!(defaults.validate().is_ok());
    let invalid = |action| {
        PaperBananaRequest::from_action(&action)
            .validate()
            .unwrap_err()
    };
    assert!(invalid(json!({"caption": "k"})).starts_with("content must not be empty"));
    assert!(invalid(json!({"content": "c"})).starts_with("caption must not be empty"));
    assert!(
        invalid(json!({"content": "c", "caption": "k", "task": "map"})).starts_with("task must be")
    );
    assert!(
        invalid(json!({"content": "c", "caption": "k", "aspect_ratio": "1:1"}))
            .starts_with("aspect_ratio")
    );
    assert!(
        invalid(json!({"content": "c", "caption": "k", "exp_mode": "x"})).starts_with("exp_mode")
    );
    assert!(consent_spec("paperbanana", &json!({"content": "c"})).is_none());
    assert!(consent_spec("paperbanana", &json!({"content": "c", "caption": "k"})).is_some());
}

#[test]
fn a_missing_repo_returns_the_install_hint() {
    let dir = TempDir::new().unwrap();
    let roots = paperbanana_roots(&dir.path().join("home"), &dir.path().join("data"));
    assert!(roots.contains(&dir.path().join("home/PaperBanana")));
    assert!(find_paperbanana_root(&roots).is_none());
    let out = dir.path().join("fig.png");
    let error = run_paperbanana_with_root(None, &request(), &out, 15).unwrap_err();
    assert_eq!(error, PAPERBANANA_INSTALL_HINT);
}

#[test]
fn an_installed_repo_produces_png_candidates_and_a_gallery() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("home/PaperBanana");
    fake_paperbanana(&root);
    let roots = paperbanana_roots(&dir.path().join("home"), &dir.path().join("data"));
    assert_eq!(find_paperbanana_root(&roots), Some(root.clone()));
    let out = dir.path().join("artifacts/fig.png");
    let pngs = run_paperbanana_with_root(Some(&root), &request(), &out, 15).unwrap();
    assert_eq!(pngs, vec![out.clone()]);
    assert!(
        fs::read_dir(dir.path().join("artifacts")).unwrap().count() == 1,
        "content file removed"
    );
    let html = wrap_png_gallery_html("Pipeline", "Figure 1 <a>", &pngs).unwrap();
    assert!(html.contains("<title>Pipeline</title>"));
    assert!(html.contains("src=\"data:image/png;base64,UE5HREFUQQ==\""));
    assert!(html.contains("<b>Figure 1.</b> Figure 1 &lt;a&gt;"));
    assert!(wrap_png_gallery_html("x", "y", &[]).is_err());
    script(&root, ".venv/bin/python", "echo broken >&2\nexit 2");
    let failed = run_paperbanana_with_root(Some(&root), &request(), &out, 15).unwrap_err();
    assert_eq!(failed, "PaperBanana exited with status 2.\nbroken");
}
