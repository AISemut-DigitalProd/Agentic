use std::fs;
use std::net::IpAddr;

use agentic_core::net::{FetchPolicy, NOT_PUBLIC, public_ip};
use agentic_core::settings::AppPaths;
use agentic_core::skills::{SkillLibrary, raw_skill_url};
use serde_json::json;
use tempfile::TempDir;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const SKILL_BODY: &str = "# Motion\n1. Animate.\n";

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    (
        dir,
        SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file()),
    )
}

fn loopback_or_public(ip: IpAddr) -> bool {
    ip.is_loopback() || public_ip(ip)
}

fn local_policy() -> FetchPolicy {
    FetchPolicy {
        allow_address: loopback_or_public,
        standard_ports_only: false,
        ..FetchPolicy::public()
    }
}

async fn skill_server(body: &str) -> MockServer {
    let server = MockServer::start().await;
    let response = ResponseTemplate::new(200).set_body_raw(body.to_string(), "text/plain");
    Mock::given(path("/SKILL.md"))
        .respond_with(response)
        .mount(&server)
        .await;
    server
}

#[test]
fn github_blob_urls_become_raw() {
    assert_eq!(
        raw_skill_url(" https://github.com/acme/skills/blob/main/motion/SKILL.md "),
        "https://raw.githubusercontent.com/acme/skills/main/motion/SKILL.md"
    );
    assert_eq!(
        raw_skill_url("https://example.org/a.md"),
        "https://example.org/a.md"
    );
}

#[tokio::test]
async fn private_urls_are_rejected_without_writing() {
    let (_dir, lib) = library();
    for url in [
        "http://127.0.0.1/SKILL.md",
        "http://192.168.1.10/x.md",
        "http://localhost/x.md",
    ] {
        let action = json!({"name": "evil", "url": url});
        let report = lib.install_action(&action, &FetchPolicy::public()).await;
        let expected =
            format!("Failed to install skill 'evil': Failed to download skill: {NOT_PUBLIC}");
        assert_eq!(report.observation, expected, "{url}");
    }
    assert!(lib.entries().is_empty());
}

#[tokio::test]
async fn non_web_urls_are_rejected() {
    let (_dir, lib) = library();
    let action = json!({"name": "x", "url": "file:///etc/passwd"});
    let report = lib.install_action(&action, &FetchPolicy::public()).await;
    assert_eq!(
        report.observation,
        "Failed to install skill 'x': Skill URL must start with http:// or https://"
    );
}

#[tokio::test]
async fn downloads_into_the_app_skill_folder() {
    let (_dir, lib) = library();
    let server = skill_server(SKILL_BODY).await;
    let action = json!({"name": "Motion Design", "url": format!("{}/SKILL.md", server.uri())});
    let report = lib.install_action(&action, &local_policy()).await;
    let path = lib.dir().join("motion-design.md");
    assert_eq!(fs::read_to_string(&path).unwrap(), SKILL_BODY);
    assert_eq!(
        report.observation,
        format!("Skill 'Motion Design' installed to {}.", path.display())
    );
    assert_eq!(
        report.log,
        format!("⬇ Skill 'Motion Design' terpasang ({})", path.display())
    );
    assert_eq!(lib.find("motion").unwrap().name, "motion-design");
}

#[tokio::test]
async fn empty_download_and_missing_source_fail() {
    let (_dir, lib) = library();
    let server = skill_server("   ").await;
    let action = json!({"name": "blank", "url": format!("{}/SKILL.md", server.uri())});
    let report = lib.install_action(&action, &local_policy()).await;
    assert_eq!(
        report.observation,
        "Failed to install skill 'blank': Skill content from URL is empty"
    );
    let report = lib
        .install_action(&json!({"name": "none"}), &local_policy())
        .await;
    assert_eq!(
        report.observation,
        "Failed to install skill 'none': Provide 'url' or 'content' for install_skill"
    );
}

#[tokio::test]
async fn inline_content_installs_without_network() {
    let (_dir, lib) = library();
    let action = json!({"name": "inline", "content": "# Inline"});
    lib.install_action(&action, &FetchPolicy::public()).await;
    assert_eq!(
        fs::read_to_string(lib.dir().join("inline.md")).unwrap(),
        "# Inline"
    );
}
