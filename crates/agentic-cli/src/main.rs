use std::process::ExitCode;
use std::sync::Arc;

use agentic_cli::args::{Command, TOKEN_ENV, parse};
use agentic_cli::bind_warning::bind_warning;
use agentic_cli::doctor_command::run_doctor;
use agentic_cli::exec_run::run_exec;
use agentic_cli::export_trajectory::run_export;
use agentic_cli::headless_runner::HeadlessRunner;
use agentic_cli::mcp_server::serve_stdio;
use agentic_cli::runner::TaskRunner;
use agentic_cli::server::serve;
use agentic_cli::token_file::resolve_token;
use agentic_core::settings::AppPaths;
use tokio::net::TcpListener;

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
        Command::Serve {
            host,
            port,
            token_file,
            ..
        } => {
            let token = resolve_token(token_file.as_deref(), std::env::var(TOKEN_ENV).ok())?;
            if let Some(warning) = bind_warning(&host) {
                eprintln!("{warning}");
            }
            let listener = TcpListener::bind((host.as_str(), port))
                .await
                .map_err(|e| e.to_string())?;
            serve(listener, token, runner).await;
            Ok(0)
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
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
