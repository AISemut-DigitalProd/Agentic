use std::process::ExitCode;
use std::sync::Arc;

use agentic_cli::args::{Command, TOKEN_ENV, parse};
use agentic_cli::mcp_server::serve_stdio;
use agentic_cli::runner::{TaskRunner, UnconfiguredRunner};
use agentic_cli::server::serve;
use tokio::net::TcpListener;

const MISSING_TOKEN: &str = "set AGENTIC_API_TOKEN before running agentic serve";

async fn execute(command: Command, runner: Arc<dyn TaskRunner>) -> Result<(), String> {
    match command {
        Command::Run { task } => {
            let answer = runner.run(&task).await?;
            println!("{answer}");
            Ok(())
        }
        Command::Mcp => serve_stdio(runner.as_ref()).await,
        Command::Serve { host, port } => {
            let token = std::env::var(TOKEN_ENV)
                .ok()
                .filter(|value| !value.is_empty())
                .ok_or(MISSING_TOKEN)?;
            let listener = TcpListener::bind((host.as_str(), port))
                .await
                .map_err(|e| e.to_string())?;
            serve(listener, token, runner).await;
            Ok(())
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
    match execute(command, Arc::new(UnconfiguredRunner)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
