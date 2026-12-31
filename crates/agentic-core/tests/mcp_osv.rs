use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agentic_core::mcp::{
    Ecosystem, McpServer, OSV_CACHE_TTL, OsvCache, OsvFuture, OsvGuard, OsvPort, StdioPool,
    extract_package,
};
use serde_json::{Value, json};
use tempfile::TempDir;

struct ScriptedPort {
    reply: Result<Value, String>,
    calls: AtomicUsize,
    last_body: std::sync::Mutex<Option<Value>>,
}

impl ScriptedPort {
    fn new(reply: Result<Value, String>) -> Arc<Self> {
        Arc::new(Self {
            reply,
            calls: AtomicUsize::new(0),
            last_body: std::sync::Mutex::new(None),
        })
    }
}

impl OsvPort for ScriptedPort {
    fn query<'a>(&'a self, body: &'a Value) -> OsvFuture<'a> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *self.last_body.lock().unwrap() = Some(body.clone());
        let reply = self.reply.clone();
        Box::pin(async move { reply })
    }
}

fn server(command: &str, args: &[&str]) -> McpServer {
    McpServer {
        name: "osv".into(),
        command: Some(command.into()),
        args: args.iter().map(|arg| arg.to_string()).collect(),
        url: None,
        env: BTreeMap::new(),
        headers: BTreeMap::new(),
        enabled: true,
        origin: agentic_core::sandbox::Origin::Global,
        sandbox: Default::default(),
    }
}

fn guard(port: Arc<ScriptedPort>, dir: &TempDir, ttl: Duration) -> OsvGuard {
    OsvGuard::new(port, OsvCache::new(dir.path().join("osv.json"), ttl))
}

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn npm_packages_parse_with_scope_and_version() {
    let scoped = extract_package("npx", &args(&["-y", "@scope/pkg@1.2.3"])).unwrap();
    assert_eq!(scoped.ecosystem, Ecosystem::Npm);
    assert_eq!(scoped.name, "@scope/pkg");
    assert_eq!(scoped.version.as_deref(), Some("1.2.3"));
    let latest = extract_package("/usr/bin/npx", &args(&["pkg@latest"])).unwrap();
    assert_eq!((latest.name.as_str(), latest.version), ("pkg", None));
}

#[test]
fn pypi_packages_parse_with_extras_and_pinned_version() {
    let pinned = extract_package("uvx", &args(&["tool[extra]==2.0"])).unwrap();
    assert_eq!(pinned.ecosystem, Ecosystem::PyPi);
    assert_eq!(pinned.name, "tool");
    assert_eq!(pinned.version.as_deref(), Some("2.0"));
    let flagged = extract_package("uvx", &args(&["--package", "real", "ignored"])).unwrap();
    assert_eq!(flagged.name, "real");
}

#[test]
fn other_commands_have_no_package() {
    assert!(extract_package("node", &args(&["server.js"])).is_none());
    assert!(extract_package("npx", &args(&["-y"])).is_none());
}

#[tokio::test]
async fn malware_advisory_blocks_with_its_id() {
    let dir = TempDir::new().unwrap();
    let reply = json!({"vulns": [
        {"id": "GHSA-1", "summary": "ordinary bug"},
        {"id": "MAL-2024-1234", "summary": "steals credentials"}
    ]});
    let port = ScriptedPort::new(Ok(reply));
    let error = guard(port.clone(), &dir, OSV_CACHE_TTL)
        .check(&server("npx", &["-y", "evil@1.0.0"]))
        .await
        .unwrap_err();
    assert!(error.contains("MAL-2024-1234"));
    assert!(!error.contains("GHSA-1"));
    let body = port.last_body.lock().unwrap().clone().unwrap();
    assert_eq!(body["package"]["ecosystem"], "npm");
    assert_eq!(body["version"], "1.0.0");
}

#[tokio::test]
async fn ordinary_vulnerabilities_do_not_block() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Ok(json!({"vulns": [{"id": "GHSA-1"}]})));
    let result = guard(port, &dir, OSV_CACHE_TTL)
        .check(&server("uvx", &["tool"]))
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn unreachable_service_fails_open_and_is_not_cached() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Err("timeout".into()));
    let guard = guard(port.clone(), &dir, OSV_CACHE_TTL);
    let target = server("npx", &["pkg"]);
    assert!(guard.check(&target).await.is_ok());
    assert!(guard.check(&target).await.is_ok());
    assert_eq!(port.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn verdicts_are_cached_on_disk_until_expiry() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Ok(json!({"vulns": [{"id": "MAL-1"}]})));
    let target = server("npx", &["evil"]);
    guard(port.clone(), &dir, OSV_CACHE_TTL)
        .check(&target)
        .await
        .unwrap_err();
    let fresh = guard(port.clone(), &dir, OSV_CACHE_TTL);
    assert!(fresh.check(&target).await.unwrap_err().contains("MAL-1"));
    assert_eq!(port.calls.load(Ordering::SeqCst), 1);
    let short_dir = TempDir::new().unwrap();
    let short = guard(port.clone(), &short_dir, Duration::ZERO);
    short.check(&target).await.unwrap_err();
    short.check(&target).await.unwrap_err();
    assert_eq!(port.calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn pool_refuses_to_launch_a_flagged_package() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Ok(json!({"vulns": [{"id": "MAL-9"}]})));
    let pool = StdioPool::default().with_osv_guard(Arc::new(guard(port, &dir, OSV_CACHE_TTL)));
    let error = pool.session(&server("npx", &["evil"])).await.err().unwrap();
    assert!(error.contains("MAL-9"));
}

#[tokio::test]
async fn block_listener_hears_every_block_including_cached_ones() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Ok(json!({"vulns": [{"id": "MAL-5"}]})));
    let heard = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = heard.clone();
    let listener = Arc::new(move |name: &str, message: &str| {
        sink.lock()
            .unwrap()
            .push((name.to_string(), message.to_string()));
    });
    let blocking = guard(port, &dir, OSV_CACHE_TTL).with_block_listener(listener);
    blocking.check(&server("npx", &["evil"])).await.unwrap_err();
    blocking.check(&server("npx", &["evil"])).await.unwrap_err();
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 2);
    assert_eq!(heard[0].0, "osv");
    assert!(heard[0].1.contains("MAL-5"));
}

#[tokio::test]
async fn block_listener_stays_silent_for_clean_packages() {
    let dir = TempDir::new().unwrap();
    let port = ScriptedPort::new(Ok(json!({"vulns": []})));
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    let listener = Arc::new(move |_: &str, _: &str| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    let clean = guard(port, &dir, OSV_CACHE_TTL).with_block_listener(listener);
    assert!(clean.check(&server("uvx", &["tool"])).await.is_ok());
    assert_eq!(count.load(Ordering::SeqCst), 0);
}
