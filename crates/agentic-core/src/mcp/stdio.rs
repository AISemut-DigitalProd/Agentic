use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tokio::process::{Child, Command};
use tokio::sync::{Mutex as AsyncMutex, oneshot};

use super::path_env::enriched_path;
use super::rpc::{INITIALIZE, INITIALIZED, initialize_params, into_result, notification, request};
use super::server::McpServer;
use super::server_requests::ServerRequestHandler;
use super::stdio_reader::{Pending, ReaderContext, SharedStdin, lock, spawn_reader, write_line};
use crate::safety::inherited_child_env;
use crate::sandbox::{LaunchEnv, launch_argv as sandboxed_argv};

fn launch_argv(server: &McpServer, command: &str) -> Result<Vec<String>, String> {
    let argv = std::iter::once(command.to_string())
        .chain(server.args.iter().cloned())
        .collect();
    let cwd = std::env::current_dir().map_err(|error| format!("cwd: {error}"))?;
    sandboxed_argv(
        argv,
        server.origin,
        server.sandbox,
        &cwd,
        &LaunchEnv::detect(),
    )
    .map_err(|error| format!("MCP server '{}': {error}", server.name))
}

pub const INIT_TIMEOUT: Duration = Duration::from_secs(30);
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
pub const TIMEOUT_ERROR: &str = "timeout";
pub const EXITED_ERROR: &str = "MCP server exited";

pub struct StdioSession {
    child: Mutex<Child>,
    stdin: SharedStdin,
    pending: Pending,
    alive: Arc<AtomicBool>,
    next_id: AtomicU64,
    pid: u32,
}

impl StdioSession {
    pub async fn spawn(
        server: &McpServer,
        handler: Arc<dyn ServerRequestHandler>,
    ) -> Result<Arc<Self>, String> {
        let session = Arc::new(Self::start(server, handler)?);
        session
            .request(INITIALIZE, initialize_params(), INIT_TIMEOUT)
            .await?;
        write_line(&session.stdin, &notification(INITIALIZED)).await?;
        Ok(session)
    }

    fn start(server: &McpServer, handler: Arc<dyn ServerRequestHandler>) -> Result<Self, String> {
        let command = server.command.as_deref().ok_or("no command")?;
        let argv = launch_argv(server, command)?;
        let mut child = Command::new(&argv[0])
            .args(&argv[1..])
            .env_clear()
            .envs(inherited_child_env())
            .env("PATH", enriched_path())
            .envs(&server.env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("spawn {command}: {error}"))?;
        let stdin = Arc::new(AsyncMutex::new(child.stdin.take().ok_or("no stdin")?));
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let pending = Pending::default();
        let alive = Arc::new(AtomicBool::new(true));
        let context = ReaderContext {
            stdin: stdin.clone(),
            pending: pending.clone(),
            alive: alive.clone(),
            handler,
        };
        spawn_reader(stdout, context);
        Ok(Self {
            pid: child.id().unwrap_or_default(),
            child: Mutex::new(child),
            stdin,
            pending,
            alive,
            next_id: AtomicU64::new(1),
        })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst) && matches!(lock(&self.child).try_wait(), Ok(None))
    }

    pub async fn request(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        if !self.alive.load(Ordering::SeqCst) {
            return Err(EXITED_ERROR.into());
        }
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (sender, receiver) = oneshot::channel();
        lock(&self.pending).insert(id, sender);
        if let Err(error) = write_line(&self.stdin, &request(id, method, &params)).await {
            lock(&self.pending).remove(&id);
            return Err(error);
        }
        match tokio::time::timeout(timeout, receiver).await {
            Ok(Ok(message)) => into_result(message),
            Ok(Err(_)) => Err(EXITED_ERROR.into()),
            Err(_) => {
                lock(&self.pending).remove(&id);
                Err(TIMEOUT_ERROR.into())
            }
        }
    }

    pub fn kill(&self) {
        let _ = lock(&self.child).start_kill();
    }
}
