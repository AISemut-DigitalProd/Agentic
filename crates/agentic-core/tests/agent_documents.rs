#[path = "documents_support/mod.rs"]
mod documents_support;
#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::sync::Arc;

use agentic_core::agent::DOCUMENTS_UNAVAILABLE;
use agentic_core::approval::{Approvals, Risk, consent_spec};
use agentic_core::documents::{
    DocumentService, ImageBackend, ImageGenerator, ImageProvider, ImageRequest, ImageResponse,
};
use agentic_core::llm::{ChatReply, ModelSpec};
use documents_support::{FakeArchive, FakePdfText};
use file_support::FileSandbox;
use replies::reply_with_call;
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;

const TICKS: usize = 8;
const DOCX_PATH: &str = "report.docx";
const DOCX_BODY: &str =
    r#"<w:document><w:body><w:p><w:r><w:t>Laporan Bulanan</w:t></w:r></w:p></w:body></w:document>"#;
const PNG_BYTES: [u8; 4] = [0x89, 0x50, 0x4e, 0x47];

struct StubGenerator;

impl ImageGenerator for StubGenerator {
    fn generate(&self, _: &ImageProvider, request: &ImageRequest) -> Result<ImageResponse, String> {
        Ok(ImageResponse {
            images: vec![PNG_BYTES.to_vec(); request.count as usize],
        })
    }
}

fn service(with_images: bool) -> DocumentService {
    let images = with_images.then(|| ImageBackend {
        generator: Arc::new(StubGenerator),
        models: vec![ModelSpec {
            label: "painter".into(),
            base_url: "https://images.example".into(),
            model: "img-1".into(),
            tags: "image".into(),
            ..ModelSpec::default()
        }],
    });
    DocumentService {
        archive: Arc::new(FakeArchive::new(&[("word/document.xml", DOCX_BODY)])),
        pdf: Arc::new(FakePdfText(String::new())),
        scanned: None,
        images,
    }
}

fn run(
    sandbox: &FileSandbox,
    service: Option<DocumentService>,
    replies: Vec<ChatReply>,
) -> Runtime {
    let tools = sandbox.tools.clone();
    let (rt, _, _) = run_configured(replies, TICKS, |rt| {
        let rt = rt.with_files(tools).with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        });
        match service {
            Some(service) => rt.with_documents(service),
            None => rt,
        }
    });
    rt
}

#[test]
fn read_document_returns_text_of_a_workspace_file() {
    let sandbox = FileSandbox::new();
    sandbox.tools.write_file(DOCX_PATH, "placeholder").unwrap();
    let call = reply_with_call("read_document", json!({"path": DOCX_PATH}));
    let rt = run(&sandbox, Some(service(false)), vec![call]);
    let output = tool_contents(&rt)[0].clone();
    assert!(output.contains("Laporan Bulanan"), "{output}");
}

#[test]
fn read_document_rejects_paths_outside_the_jail() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("read_document", json!({"path": "../../etc/passwd"}));
    let rt = run(&sandbox, Some(service(false)), vec![call]);
    assert!(tool_contents(&rt)[0].starts_with("Error:"));
}

#[test]
fn document_tools_report_when_unconfigured() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("read_document", json!({"path": DOCX_PATH}));
    let rt = run(&sandbox, None, vec![call]);
    assert_eq!(tool_contents(&rt)[0], DOCUMENTS_UNAVAILABLE);
}

#[test]
fn generate_image_is_never_a_read_only_action() {
    let spec = consent_spec("generate_image", &json!({"prompt": "kucing"})).unwrap();
    assert!(!matches!(spec.risk, Risk::Read));
}

#[test]
fn generate_image_saves_png_artifacts() {
    let sandbox = FileSandbox::new();
    let call = reply_with_call("generate_image", json!({"prompt": "kucing", "count": 2}));
    let rt = run(&sandbox, Some(service(true)), vec![call]);
    let observation = tool_contents(&rt)[0].clone();
    let saved: Vec<&str> = observation
        .lines()
        .filter(|line| line.starts_with("artifacts/images/"))
        .collect();
    assert_eq!(saved.len(), 2);
    assert!(observation.contains("chat"));
    for line in saved {
        let name = line.trim_start_matches("artifacts/");
        let path = sandbox.tools.artifacts.join(name);
        assert_eq!(fs::read(path).unwrap(), PNG_BYTES);
    }
}
