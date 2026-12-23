mod command;
mod consent;
mod load;
mod outcome;
mod registry;
mod response;
mod run;
mod spec;

pub use consent::{ConsentFuture, ConsentPort, ConsentStore};
pub use load::load_shell_hooks;
pub use outcome::{BLOCK_EXIT_CODE, DEFAULT_BLOCK_MESSAGE, HookOutcome};
pub use registry::{HookCall, ShellHooks};
pub use spec::{HookEvent, HookSpec, parse_hooks};
