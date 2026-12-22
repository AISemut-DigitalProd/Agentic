pub const CONTEXT_JS: &str = concat!(
    "(function(){",
    include_str!("../../assets/js/context/refs.js"),
    include_str!("../../assets/js/context/elements.js"),
    include_str!("../../assets/js/context/page_state.js"),
    include_str!("../../assets/js/context/site_tools.js"),
    include_str!("../../assets/js/context/marks.js"),
    include_str!("../../assets/js/context/main.js"),
    "return agenticContext();})()"
);
