use std::process::ExitCode;
use std::sync::Arc;

use agentic_core::settings::AppPaths;
use tokio::net::TcpListener;

use crate::args::{Command, TOKEN_ENV, parse};
use crate::bind_warning::bind_warning;
use crate::doctor_command::run_doctor;
use crate::exec_run::run_exec;
use crate::export_trajectory::run_export;
use crate::headless_runner::HeadlessRunner;
use crate::mcp_server::serve_stdio;
use crate::runner::TaskRunner;
use crate::server::serve;
use crate::token_file::resolve_token;

async fn execute(command: Command, runner: Arc<dyn TaskRunner>) -> Result<u8, String> {
    match command {
        Command::Exec(req) => Ok(run_exec(&req).await.exit_code),
        Command::Run { task, .. } => {
            let answer = runner.run(&task).await?;
            println!("{answer}");
            Ok(0)
        }
        Command::Mcp { .. } => {
            serve_stdio(runner.as_ref()).await?;
            Ok(0)
        }
        Command::Doctor => {
            println!("{}", run_doctor()?);
            Ok(0)
        }
        Command::ExportTrajectory(request) => {
            println!("{}", run_export(&request, &AppPaths::from_env())?);
            Ok(0)
        }
        Command::Version | Command::Help => Ok(0),
        Command::Serve { host, port, token_file, .. } => {
            let token = resolve_token(token_file.as_deref(), std::env::var(TOKEN_ENV).ok())?;
            if let Some(warning) = bind_warning(&host) {
                eprintln!("{warning}");
            }
            let listener = TcpListener::bind((host.as_str(), port)).await.map_err(|e| e.to_string())?;
            serve(listener, token, runner).await;
            Ok(0)
        }
    }
}

pub async fn run_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    if let Some(text) = command.info_text() {
        println!("{text}");
        return ExitCode::SUCCESS;
    }
    let runner = Arc::new(HeadlessRunner::new(command.yes()));
    match execute(command, runner).await {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
