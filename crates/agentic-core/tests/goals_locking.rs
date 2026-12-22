use agentic_core::goals::GoalStore;
use std::sync::Arc;
use std::thread;
use tempfile::tempdir;

const NOW: u64 = 1_000;
const WRITERS: usize = 6;
const CARDS_PER_WRITER: usize = 5;

#[test]
fn concurrent_writers_lose_no_cards() {
    let dir = tempdir().unwrap();
    let path = Arc::new(dir.path().join("goals.json"));
    let goal = GoalStore::new(path.as_ref().clone())
        .create_goal("Shared", "Concurrent", NOW)
        .unwrap();
    let handles: Vec<_> = (0..WRITERS)
        .map(|writer| {
            let path = Arc::clone(&path);
            let goal_id = goal.id.clone();
            thread::spawn(move || {
                let store = GoalStore::new(path.as_ref().clone());
                for index in 0..CARDS_PER_WRITER {
                    let title = format!("card-{writer}-{index}");
                    store.add_card(&goal_id, &title, "detail", NOW).unwrap();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let stored = GoalStore::new(path.as_ref().clone()).get(&goal.id).unwrap();
    assert_eq!(stored.cards.len(), WRITERS * CARDS_PER_WRITER);
    let mut ids: Vec<_> = stored.cards.iter().map(|card| card.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), WRITERS * CARDS_PER_WRITER);
}

#[test]
fn second_store_sees_changes_made_by_the_first() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("goals.json");
    let first = GoalStore::new(path.clone());
    let second = GoalStore::new(path);
    let goal = first.create_goal("One", "", NOW).unwrap();
    second.add_card(&goal.id, "From second", "", NOW).unwrap();
    first.add_card(&goal.id, "From first", "", NOW).unwrap();
    assert_eq!(first.get(&goal.id).unwrap().cards.len(), 2);
}
