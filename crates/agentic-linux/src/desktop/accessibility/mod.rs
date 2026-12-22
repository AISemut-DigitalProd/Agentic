mod click;
mod element;
mod fallback;
mod filter;
mod marks;
mod parse;
mod port;
mod render;
mod snapshot;

pub use element::UiElement;
pub use marks::{Mark, MarkStore, STALE_MARKS};
pub use port::{ATSPI_UNAVAILABLE, AccessibilityPort, AtspiShell};
pub use render::render_marks;
pub use snapshot::{SOURCE_ATSPI, SOURCE_SCREEN, desktop_marks};
