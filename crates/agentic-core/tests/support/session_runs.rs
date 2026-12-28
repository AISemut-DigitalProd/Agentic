#![allow(dead_code)]

use std::path::{Path, PathBuf};

use agentic_core::checkpoint::{RunCheckpoint, RunStore};
use serde_json::{Value, json};
use tempfile::TempDir;

pub const SYSTEM_PROMPT: &str = "harga tiket kereta selalu";

pub fn empty_store() -> (TempDir, RunStore) {
    let dir = TempDir::new().unwrap();
    let store = RunStore::at(dir.path().join("agent-runs"));
    (dir, store)
}

pub fn save_run(
    store: &RunStore,
    task: &str,
    messages: Vec<Value>,
    done: bool,
    at: u64,
) -> PathBuf {
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: task.into(),
        messages,
        done,
        at,
        ..RunCheckpoint::default()
    };
    store.save(&path, &checkpoint).unwrap();
    path
}

pub fn run_id(path: &Path) -> String {
    path.file_stem().unwrap().to_str().unwrap().to_string()
}

pub fn system() -> Value {
    json!({"role": "system", "content": SYSTEM_PROMPT})
}

pub fn user(text: &str) -> Value {
    json!({"role": "user", "content": text})
}

pub fn assistant(text: &str) -> Value {
    json!({"role": "assistant", "content": text})
}

pub fn continued_lineage(store: &RunStore) -> (String, String) {
    let first_task = "rencana liburan ke Bali";
    let first_answer = assistant("Bali paling bagus dikunjungi bulan Juli");
    let first = save_run(
        store,
        first_task,
        vec![system(), user(first_task), first_answer.clone()],
        true,
        10,
    );
    let second_task = "cari hotel murah di Ubud";
    let second = save_run(
        store,
        second_task,
        vec![
            system(),
            user(first_task),
            first_answer,
            user(second_task),
            assistant("Hotel murah di Ubud mulai 300 ribu"),
        ],
        true,
        20,
    );
    (run_id(&first), run_id(&second))
}
