pub mod args;
pub mod auth;
pub mod bind_warning;
pub mod compact_command;
pub mod doctor_command;
mod documents_setup;
pub mod drive;
pub mod eval;
pub mod export_trajectory;
pub mod headless_executor;
pub mod headless_runner;
pub mod http;
pub mod limits;
pub mod mcp_server;
pub mod openai;
pub mod reply;
pub mod resume_target;
pub mod run_args;
pub mod run_options;
pub mod run_outcome;
pub mod run_probe;
pub mod runner;
pub mod runs_command;
mod runtime_setup;
pub mod server;
pub mod skills_command;
pub mod slash_command;
pub mod smart_setup;
pub mod sse;
pub mod stderr_ui;
pub mod stream_events;
pub mod token_file;
pub mod trust_command;

#[cfg(test)]
mod args_tests;
#[cfg(test)]
mod compact_command_tests;
#[cfg(test)]
mod doctor_command_tests;
#[cfg(test)]
mod drive_tests;
#[cfg(test)]
mod eval_denial_tests;
#[cfg(test)]
mod eval_policy_tests;
#[cfg(test)]
mod eval_report_tests;
#[cfg(test)]
mod eval_tests;
#[cfg(test)]
mod eval_workspace_tests;
#[cfg(test)]
mod http_tests;
#[cfg(test)]
mod run_args_tests;
#[cfg(test)]
mod run_outcome_tests;
#[cfg(test)]
mod runs_command_tests;
#[cfg(test)]
mod server_tests;
#[cfg(test)]
mod skills_command_tests;
#[cfg(test)]
mod slash_command_tests;
#[cfg(test)]
mod stream_events_tests;
#[cfg(test)]
mod trust_command_tests;
