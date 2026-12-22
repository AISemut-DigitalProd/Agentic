mod activity;
mod approval_queue;
mod categories;
mod clock;
mod error;
mod filter;
mod gate_bridge;
mod guard;
mod pin;
mod policy;
mod profile;
mod quota;
mod report;
mod safe_search;
mod session;
mod store_io;
mod study;

pub use activity::{ActivityEvent, ActivityKind, ActivityLog};
pub use approval_queue::{ApprovalKind, ApprovalQueue, ApprovalRequest, ApprovalStatus};
pub use categories::{ALL_CATEGORIES, Category, host_matches};
pub use clock::{LocalTime, SECS_PER_DAY};
pub use error::ParentalError;
pub use filter::{FilterDecision, FilterSettings};
pub use gate_bridge::{ChildGate, classify_tool, gate_child_action, request_outside_allow_list};
pub use guard::{
    PageScan, TAMPER_REFUSAL, TOOL_REFUSAL, check_chat, check_tool_call, is_tamper_attempt,
    scan_page,
};
pub use policy::{DEFAULT_APPROVAL_TTL_SECS, ParentalPolicy, PolicyStore};
pub use profile::{PARENTAL_DIR, ProfileKind, ProfileStore, SESSION_TTL_SECS};
pub use quota::{Access, DayUsage, TimeLimits, UsageLedger, Window};
pub use report::{DailyReport, build_report, is_dangerous_topic};
pub use safe_search::force_safe_search;
pub use session::ParentSession;
pub use study::{child_prompt, safety_prompt, study_prompt};
