use agentic_core::delegate::{DEFAULT_ROLE, validate_output};
use agentic_core::goals::{
    CARD_ROLE, Column, EMPTY_GOAL_TITLE_ERROR, EvidenceLink, GoalStatus, GoalStore,
    UNKNOWN_CARD_ERROR, card_brief, card_output_schema, card_worker_messages,
};
use tempfile::{TempDir, tempdir};

const NOW: u64 = 100;
const LATER: u64 = 200;
const STEP: u32 = 3;
const STORE_DIR: &str = "nested";
const STORE_FILE: &str = "goals.json";

fn store() -> (TempDir, GoalStore) {
    let dir = tempdir().unwrap();
    let store = GoalStore::new(dir.path().join(STORE_DIR).join(STORE_FILE));
    (dir, store)
}

fn replay_link() -> EvidenceLink {
    EvidenceLink {
        run_id: "run-1".into(),
        step: Some(STEP),
    }
}

#[test]
fn goals_persist_across_store_instances() {
    let (dir, store) = store();
    let goal = store.create_goal("Ship v1", "Release it", NOW).unwrap();
    store.add_card(&goal.id, "Write docs", "", NOW).unwrap();
    let reopened = GoalStore::new(dir.path().join(STORE_DIR).join(STORE_FILE));
    let loaded = reopened.get(&goal.id).unwrap();
    assert_eq!(loaded.cards.len(), 1);
    assert_eq!(loaded.cards[0].column, Column::Todo);
}

#[test]
fn rejects_empty_titles_and_unknown_ids() {
    let (_dir, store) = store();
    assert_eq!(
        store.create_goal("  ", "", NOW).unwrap_err(),
        EMPTY_GOAL_TITLE_ERROR
    );
    let goal = store.create_goal("G", "", NOW).unwrap();
    assert_eq!(
        store
            .move_card(&goal.id, "card-9", Column::Done, NOW)
            .unwrap_err(),
        UNKNOWN_CARD_ERROR
    );
}

#[test]
fn cards_move_between_columns_and_goal_finishes() {
    let (_dir, store) = store();
    let goal = store.create_goal("G", "", NOW).unwrap();
    let first = store.add_card(&goal.id, "A", "", NOW).unwrap();
    let second = store.add_card(&goal.id, "B", "", NOW).unwrap();
    assert_eq!(store.next_card(&goal.id).unwrap().id, first.id);
    store
        .move_card(&goal.id, &second.id, Column::Doing, LATER)
        .unwrap();
    assert_eq!(store.next_card(&goal.id).unwrap().id, second.id);
    store
        .move_card(&goal.id, &first.id, Column::Done, LATER)
        .unwrap();
    let updated = store
        .move_card(&goal.id, &second.id, Column::Done, LATER)
        .unwrap();
    assert!(updated.is_finished());
    assert_eq!(updated.cards_in(Column::Done).len(), 2);
    assert_eq!(updated.updated_at, LATER);
    assert!(store.next_card(&goal.id).is_none());
    let archived = store
        .set_status(&goal.id, GoalStatus::Archived, LATER)
        .unwrap();
    assert_eq!(archived.status, GoalStatus::Archived);
    assert!(store.remove_goal(&goal.id));
    assert!(store.list().is_empty());
}

#[test]
fn evidence_links_are_deduplicated() {
    let (_dir, store) = store();
    let goal = store.create_goal("G", "", NOW).unwrap();
    let card = store.add_card(&goal.id, "A", "", NOW).unwrap();
    store
        .link_evidence(&goal.id, &card.id, replay_link(), NOW)
        .unwrap();
    let updated = store
        .link_evidence(&goal.id, &card.id, replay_link(), NOW)
        .unwrap();
    assert_eq!(updated.cards[0].evidence.len(), 1);
}

#[test]
fn card_becomes_delegate_brief_and_contract() {
    let (_dir, store) = store();
    let goal = store.create_goal("Ship v1", "Release it", NOW).unwrap();
    let card = store
        .add_card(&goal.id, "Write docs", "Cover CLI", NOW)
        .unwrap();
    let goal = store
        .link_evidence(&goal.id, &card.id, replay_link(), NOW)
        .unwrap();
    let card = goal.cards[0].clone();
    let brief = card_brief(&goal, &card);
    assert_eq!(brief.goal, "Write docs");
    assert_eq!(brief.role, CARD_ROLE);
    assert_ne!(brief.role, DEFAULT_ROLE);
    assert!(brief.context.contains("Ship v1"));
    assert!(brief.context.contains("run run-1 step 3"));
    let plain = card_worker_messages(&goal, &card, false);
    let contracted = card_worker_messages(&goal, &card, true);
    let user_text =
        |messages: &[serde_json::Value]| messages[1]["content"].as_str().unwrap().to_string();
    assert!(user_text(&contracted).contains("OUTPUT CONTRACT"));
    assert!(!user_text(&plain).contains("OUTPUT CONTRACT"));
    let schema = card_output_schema();
    assert!(validate_output(r#"{"summary":"ok","completed":true}"#, &schema).is_ok());
    assert!(validate_output(r#"{"summary":"ok"}"#, &schema).is_err());
}
