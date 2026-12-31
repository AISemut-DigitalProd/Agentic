use std::process::ExitCode;
use std::sync::Arc;

use agentic_cli::args::{Command, TOKEN_ENV, parse};
use agentic_cli::bind_warning::bind_warning;
use agentic_cli::compact_command::run_compact;
use agentic_cli::doctor_command::run_doctor;
use agentic_cli::eval::run_eval;
use agentic_cli::export_trajectory::run_export;
use agentic_cli::headless_runner::HeadlessRunner;
use agentic_cli::mcp_server::serve_stdio;
use agentic_cli::run_outcome::{RunReport, build_report, build_stream_final};
use agentic_cli::runner::TaskRunner;
use agentic_cli::runs_command::run_runs;
use agentic_cli::server::serve;
use agentic_cli::skills_command::run_skills;
use agentic_cli::slash_command::{expand_task, run_commands};
use agentic_cli::token_file::resolve_token;
use agentic_cli::trust_command::run_trust;
use agentic_core::settings::AppPaths;
use tokio::net::TcpListener;

async fn execute(command: Command, runner: Arc<dyn TaskRunner>) -> Result<(), String> {
    match command {
        Command::Run {
            task, json, stream, ..
        } => {
            let folder = std::env::current_dir().ok();
            let task = expand_task(&AppPaths::from_env(), folder.as_deref(), &task);
            let result = runner.run(&task).await;
            let report = match stream {
                true => build_stream_final(result),
                false => build_report(result, json),
            };
            print_report(&report);
            std::process::exit(i32::from(report.exit_code))
        }
        Command::Mcp { .. } => serve_stdio(runner.as_ref()).await,
        Command::Runs => {
            println!("{}", run_runs(&AppPaths::from_env()));
            Ok(())
        }
        Command::Compact { run_id } => {
            println!("{}", run_compact(&AppPaths::from_env(), &run_id)?);
            Ok(())
        }
        Command::Skills(action) => {
            println!("{}", run_skills(&AppPaths::from_env(), &action)?);
            Ok(())
        }
        Command::Commands => {
            let folder = std::env::current_dir().ok();
            println!("{}", run_commands(&AppPaths::from_env(), folder.as_deref()));
            Ok(())
        }
        Command::Doctor => {
            println!("{}", run_doctor()?);
            Ok(())
        }
        Command::Trust { path } => {
            println!("{}", run_trust(&AppPaths::from_env(), path.as_deref())?);
            Ok(())
        }
        Command::Eval(request) => {
            let outcome = run_eval(&request).await;
            match &outcome {
                Ok(summary) => println!("{summary}"),
                Err(message) => eprintln!("{message}"),
            }
            std::process::exit(i32::from(outcome.is_err()))
        }
        Command::ExportTrajectory(request) => {
            println!("{}", run_export(&request, &AppPaths::from_env())?);
            Ok(())
        }
        Command::Version | Command::Help | Command::RunHelp => Ok(()),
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
            Ok(())
        }
    }
}

fn print_report(report: &RunReport) {
    if let Some(text) = &report.stdout {
        println!("{text}");
    }
    if let Some(text) = &report.stderr {
        eprintln!("{text}");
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
    let mut runner = HeadlessRunner::new(command.yes());
    if let Command::Run {
        max_steps,
        plan,
        stream,
        resume,
        ..
    } = &command
    {
        runner = runner
            .with_max_steps(*max_steps)
            .with_plan_mode(*plan)
            .with_stream(*stream)
            .with_resume(resume.clone());
    }
    let runner = Arc::new(runner);
    match execute(command, runner).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
