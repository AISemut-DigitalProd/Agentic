mod consent;
mod control;
mod dedupe_tidier;
mod learner;
mod lifecycle;
mod reminder;
mod tidy;

pub use consent::ProfileConsent;
pub use control::{ProfileEntry, UserProfile};
pub use dedupe_tidier::DedupeTidier;
pub use learner::{
    FAVOURITE_SITE_PREFIX, MAX_FAVOURITE_SITES, MIN_VISITS_FOR_FAVOURITE, PREFERRED_FORMAT_PREFIX,
    learn_from_visits,
};
pub use lifecycle::{ProfileLifecycle, SessionReport};
pub use reminder::{
    ProfileReminderState, ReminderPolicy, SESSIONS_BETWEEN_TIDY, TIDY_SIZE_PERCENT,
};
pub use tidy::{ProfileTidier, run_tidy_if_due, tidy_prompt};
