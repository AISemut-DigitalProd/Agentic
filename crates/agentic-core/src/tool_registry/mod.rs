mod adapters;
mod builtin;
mod coerce;
mod live;
mod registry;
mod schema;
mod spec;
mod validate;

pub use adapters::{mcp_server_label, mcp_server_specs, webmcp_spec};
pub use coerce::repair_arguments;
pub use live::LiveTools;
pub use registry::{Admission, ToolRegistry};
pub use spec::{ArgKind, ToolSource, ToolSpec};
pub use validate::{Rejection, validate};
