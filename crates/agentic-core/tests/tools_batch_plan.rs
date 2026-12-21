use agentic_core::llm::ToolCall;
use agentic_core::tools::{BatchSegment, ScopePath, plan_batch, should_parallelize_batch};
use serde_json::{Value, json};

fn call(name: &str, arguments: Value) -> ToolCall {
    ToolCall {
        id: format!("id_{name}"),
        name: name.to_string(),
        arguments,
    }
}

fn read(path: &str) -> ToolCall {
    call("read_file", json!({ "path": path }))
}

fn scope(raw: &str) -> ScopePath {
    ScopePath::normalize(raw).unwrap()
}

#[test]
fn disjoint_read_only_paths_form_one_parallel_segment() {
    let calls = vec![
        read("notes/a.txt"),
        read("./notes/b.txt"),
        call("list_dir", json!({ "path": "docs" })),
        call("search_files", json!({ "query": "x", "path": "src" })),
    ];
    assert_eq!(plan_batch(&calls), vec![BatchSegment::Parallel(4)]);
    assert!(should_parallelize_batch(&calls));
}

#[test]
fn overlapping_paths_split_the_run() {
    let calls = vec![
        read("notes/a.txt"),
        call("list_dir", json!({ "path": "notes" })),
    ];
    assert_eq!(plan_batch(&calls), vec![BatchSegment::Sequential(2)]);
    assert!(!should_parallelize_batch(&calls));
}

#[test]
fn repeated_path_starts_a_new_run() {
    let calls = vec![read("a.txt"), read("b.txt"), read("a.txt"), read("c.txt")];
    assert_eq!(
        plan_batch(&calls),
        vec![BatchSegment::Parallel(2), BatchSegment::Parallel(2)]
    );
    assert!(!should_parallelize_batch(&calls));
}

#[test]
fn write_tool_runs_sequentially() {
    let calls = vec![
        read("a.txt"),
        call("write_file", json!({ "path": "b.txt", "content": "x" })),
    ];
    assert_eq!(plan_batch(&calls), vec![BatchSegment::Sequential(2)]);
    assert!(!should_parallelize_batch(&calls));
}

#[test]
fn unclear_scope_is_a_barrier_between_parallel_runs() {
    let calls = vec![
        read("a.txt"),
        read("b.txt"),
        call("list_workspace_files", json!({})),
        read("c.txt"),
        read("d.txt"),
    ];
    assert_eq!(
        plan_batch(&calls),
        vec![
            BatchSegment::Parallel(2),
            BatchSegment::Sequential(1),
            BatchSegment::Parallel(2),
        ]
    );
}

#[test]
fn missing_or_escaping_paths_are_unclear() {
    let calls = vec![
        read("a.txt"),
        call("read_file", json!({})),
        read("../secret.txt"),
        call("read_file", json!("a.txt")),
        read("b.txt"),
    ];
    assert_eq!(plan_batch(&calls), vec![BatchSegment::Sequential(5)]);
}

#[test]
fn listing_without_path_covers_the_whole_workspace() {
    let calls = vec![call("list_dir", json!({})), read("a.txt")];
    assert_eq!(plan_batch(&calls), vec![BatchSegment::Sequential(2)]);
}

#[test]
fn single_call_never_parallelizes() {
    assert!(!should_parallelize_batch(&[read("a.txt")]));
    assert!(!should_parallelize_batch(&[]));
}

#[test]
fn scope_paths_overlap_only_on_shared_prefix() {
    assert!(scope("notes").overlaps(&scope("notes/a.txt")));
    assert!(scope(".").overlaps(&scope("a.txt")));
    assert!(scope("/abs").overlaps(&scope("rel")));
    assert!(!scope("notes/a.txt").overlaps(&scope("notes/b.txt")));
    assert!(!scope("note").overlaps(&scope("notes")));
    assert_eq!(scope("./a//b/"), scope("a/b"));
    assert!(ScopePath::normalize("a/../b").is_none());
    assert!(ScopePath::normalize("  ").is_none());
}
