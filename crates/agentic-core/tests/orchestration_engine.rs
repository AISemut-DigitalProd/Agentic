use std::sync::Arc;

use agentic_core::orchestration::{
    ExecFuture, OrchestrationHub, SubagentRunRecord, SwarmBoard, WorkflowExecutor, WorkflowPhase,
    WorkflowSpec, WorkflowTask, execute_workflow, parse_mentions,
};

struct MockExecutor;

impl WorkflowExecutor for MockExecutor {
    fn run_task(&self, role: String, prompt: String, preferred_model: String) -> ExecFuture {
        Box::pin(async move {
            let model = if preferred_model.is_empty() { "mock-9router".into() } else { preferred_model };
            Ok((format!("OK[{role}]: {prompt}"), model))
        })
    }
}

#[tokio::test]
async fn workflow_parallel_sequence_and_aggregate_work() {
    let spec = WorkflowSpec {
        name: "Audit Pipeline".into(),
        max_concurrency: 3,
        phases: vec![
            WorkflowPhase {
                name: "fanout".into(),
                mode: "parallel".into(),
                tasks: vec![
                    WorkflowTask { id: "sec".into(), role: "reviewer".into(), prompt: "scan auth".into(), model: "deepseek".into() },
                    WorkflowTask { id: "perf".into(), role: "analyst".into(), prompt: "scan sql".into(), model: "".into() },
                ],
            },
            WorkflowPhase {
                name: "refine".into(),
                mode: "sequence".into(),
                tasks: vec![WorkflowTask {
                    id: "plan".into(),
                    role: "planner".into(),
                    prompt: "Merge {{sec}} + {{perf}}".into(),
                    model: "".into(),
                }],
            },
        ],
        aggregate_prompt: "Summarize final findings".into(),
    };
    let report = execute_workflow("wf-1".into(), spec, Arc::new(MockExecutor)).await;
    assert!(report.ok);
    assert_eq!(report.phases.len(), 2);
    assert_eq!(report.phases[0].steps.len(), 2);
    assert!(report.phases[1].steps[0].output.contains("OK[reviewer]: scan auth"));
    assert!(report.final_output.contains("OK[aggregator]"));
}

#[test]
fn swarm_board_and_hub_track_members_and_mentions() {
    let mut board = SwarmBoard::default();
    board.set_title("Release Sprint");
    let m1 = board.add_member("Coder-1", "coder", "deepseek-v4.1-flash", "Fix parser").unwrap();
    assert_eq!(m1.name, "coder-1");
    let msg = board.post("coordinator", "@coder-1 @reviewer please verify patch");
    assert_eq!(msg.to, vec!["coder-1".to_string(), "reviewer".to_string()]);
    assert_eq!(parse_mentions("ping @planner_a!"), vec!["planner_a".to_string()]);
    board.kill_member("coder-1").unwrap();
    assert!(board.live_member("coder-1").is_none());

    let hub = OrchestrationHub::default();
    let id = hub.next_id("sub");
    hub.upsert_subagent(SubagentRunRecord {
        id: id.clone(),
        role: "researcher".into(),
        goal: "Check benchmarks".into(),
        model: "auto".into(),
        state: "done".into(),
        worktree: String::new(),
        output: "Verified".into(),
        duration_ms: 12,
    });
    assert_eq!(hub.subagents.lock().unwrap().len(), 1);
}
