use agentic_core::write_approval::{
    ApprovalFuture, DENIED_MESSAGE, InlineApprovalPort, PendingStore, SkillAuthor, SkillWrite,
    Subsystem, WriteGateConfig, WriteOrigin, author_for, evaluate_gate, is_unattended_review,
    parse_gate_flag, tag_skill_markdown,
};
use serde_json::json;

struct FixedAnswer(Option<bool>);

impl InlineApprovalPort for FixedAnswer {
    fn confirm(&self, _summary: &str) -> ApprovalFuture<'_> {
        let answer = self.0;
        Box::pin(async move { answer })
    }
}

const BOTH_ON: WriteGateConfig = WriteGateConfig {
    memory: true,
    skills: true,
};

#[test]
fn stage_list_get_discard_roundtrip() {
    let home = tempfile::tempdir().unwrap();
    let store = PendingStore::new(home.path());
    let record = store
        .stage_write(
            Subsystem::Memory,
            "add",
            "remember tea",
            WriteOrigin::Foreground,
            json!({"text": "likes tea"}),
        )
        .unwrap();
    assert_eq!(record.id.len(), 8);
    assert_eq!(store.pending_count(Subsystem::Memory), 1);
    assert_eq!(store.pending_count(Subsystem::Skills), 0);
    assert_eq!(
        store.get_pending(Subsystem::Memory, &record.id),
        Some(record.clone())
    );
    assert!(store.discard_pending(Subsystem::Memory, &record.id));
    assert!(!store.discard_pending(Subsystem::Memory, &record.id));
    assert_eq!(store.pending_count(Subsystem::Memory), 0);
}

#[test]
fn store_rejects_path_traversal_ids() {
    let home = tempfile::tempdir().unwrap();
    let store = PendingStore::new(home.path());
    assert!(
        store
            .get_pending(Subsystem::Memory, "../../etc/passwd")
            .is_none()
    );
    assert!(!store.discard_pending(Subsystem::Skills, "../x"));
}

#[test]
fn records_persist_across_store_instances() {
    let home = tempfile::tempdir().unwrap();
    PendingStore::new(home.path())
        .stage_write(
            Subsystem::Skills,
            "create",
            "s",
            WriteOrigin::BackgroundReview,
            json!({}),
        )
        .unwrap();
    assert_eq!(
        PendingStore::new(home.path())
            .list_pending(Subsystem::Skills)
            .len(),
        1
    );
}

#[tokio::test]
async fn gate_off_allows() {
    let decision = evaluate_gate(
        &WriteGateConfig::default(),
        Subsystem::Skills,
        WriteOrigin::BackgroundReview,
        "s",
        &FixedAnswer(None),
    )
    .await;
    assert!(decision.allow && !decision.stage && !decision.blocked);
}

#[tokio::test]
async fn skills_and_background_writes_are_staged() {
    let skills = evaluate_gate(
        &BOTH_ON,
        Subsystem::Skills,
        WriteOrigin::Foreground,
        "s",
        &FixedAnswer(Some(true)),
    )
    .await;
    assert!(skills.stage && !skills.allow);
    assert!(skills.message.unwrap().contains("/skills pending"));
    let background = evaluate_gate(
        &BOTH_ON,
        Subsystem::Memory,
        WriteOrigin::BackgroundReview,
        "s",
        &FixedAnswer(Some(true)),
    )
    .await;
    assert!(background.stage);
    assert!(background.message.unwrap().contains("/memory pending"));
}

#[tokio::test]
async fn foreground_memory_uses_inline_answer() {
    let run = |answer| {
        evaluate_gate(
            &BOTH_ON,
            Subsystem::Memory,
            WriteOrigin::Foreground,
            "s",
            answer,
        )
    };
    assert!(run(&FixedAnswer(Some(true))).await.allow);
    let denied = run(&FixedAnswer(Some(false))).await;
    assert!(denied.blocked && !denied.allow);
    assert_eq!(denied.message.as_deref(), Some(DENIED_MESSAGE));
    assert!(run(&FixedAnswer(None)).await.stage);
}

#[test]
fn gate_flag_parsing() {
    for truthy in ["on", "TRUE", " yes ", "1", "approve", "enabled"] {
        assert!(parse_gate_flag(truthy), "{truthy}");
    }
    for falsy in ["off", "", "no", "0"] {
        assert!(!parse_gate_flag(falsy), "{falsy}");
    }
}

#[test]
fn provenance_tags_agent_and_user_skills() {
    assert_eq!(
        author_for(WriteOrigin::BackgroundReview),
        SkillAuthor::AgentMade
    );
    assert_eq!(
        author_for(WriteOrigin::Foreground),
        SkillAuthor::UserRequested
    );
    assert!(is_unattended_review(WriteOrigin::BackgroundReview, false));
    assert!(!is_unattended_review(WriteOrigin::BackgroundReview, true));
    assert!(!is_unattended_review(WriteOrigin::Foreground, false));

    let plain = tag_skill_markdown("# Title\nbody", SkillAuthor::AgentMade);
    assert!(plain.starts_with("---\nprovenance: agent-made\n---\n# Title"));

    let framed = "---\nname: x\nprovenance: user-requested\n---\nbody";
    let retagged = tag_skill_markdown(framed, SkillAuthor::AgentMade);
    assert_eq!(retagged.matches("provenance:").count(), 1);
    assert!(retagged.contains("provenance: agent-made"));
    assert!(retagged.contains("name: x"));
}

#[test]
fn skill_gists_describe_changes() {
    let create = SkillWrite::Create {
        name: "tea",
        content: "---\ndescription: brew tea\n---\nbody",
    };
    assert_eq!(create.action(), "create");
    assert!(create.gist().contains("brew tea"));
    let patch = SkillWrite::Patch {
        name: "tea",
        old: "a\nb",
        new: "c",
    };
    assert_eq!(patch.gist(), "patch skill 'tea': +1/-2 lines");
    assert!(
        SkillWrite::Delete { name: "tea" }
            .gist()
            .contains("delete skill 'tea'")
    );
}
