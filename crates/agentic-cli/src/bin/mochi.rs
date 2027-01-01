#[tokio::main]
async fn main() -> std::process::ExitCode {
    agentic_cli::cli_entry::run_cli().await
}
