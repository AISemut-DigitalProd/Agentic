pub const TAB_STRIP_HEIGHT: f64 = 40.0;
pub const NAV_BAR_HEIGHT: f64 = 40.0;
pub const AGENT_PANEL_WIDTH: f64 = 420.0;
pub const RAIL_WIDTH: f64 = 76.0;
const SPLIT_DIVISOR: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelMode {
    #[default]
    Side,
    Split,
    Full,
    Ide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellLayout {
    pub tab_strip: Rect,
    pub page: Rect,
    pub panel: Rect,
}

pub fn compute_layout(width: u32, height: u32, scale: f64, mode: PanelMode) -> ShellLayout {
    let strip_height = to_physical(TAB_STRIP_HEIGHT, scale).min(height);
    let chrome_height = to_physical(TAB_STRIP_HEIGHT + NAV_BAR_HEIGHT, scale).min(height);
    let below_strip = height.saturating_sub(strip_height);
    let below_chrome = height.saturating_sub(chrome_height);
    match mode {
        PanelMode::Side => {
            let panel_width = to_physical(AGENT_PANEL_WIDTH, scale).min(width);
            docked_layout(width, height, panel_width, chrome_height, below_chrome)
        }
        PanelMode::Split => {
            let panel_width = width - width / SPLIT_DIVISOR;
            docked_layout(width, height, panel_width, chrome_height, below_chrome)
        }
        PanelMode::Full => full_layout(width, height, scale, strip_height, below_strip),
        PanelMode::Ide => ShellLayout {
            tab_strip: Rect { x: 0, y: 0, w: 0, h: 0 },
            page: Rect { x: 0, y: 0, w: 0, h: 0 },
            panel: Rect { x: 0, y: 0, w: width, h: height },
        },
    }
}

fn docked_layout(
    width: u32,
    height: u32,
    panel_width: u32,
    strip_height: u32,
    below_strip: u32,
) -> ShellLayout {
    let page_width = width.saturating_sub(panel_width);
    let page_height = if page_width == 0 { 0 } else { below_strip };
    ShellLayout {
        tab_strip: Rect {
            x: 0,
            y: 0,
            w: page_width,
            h: strip_height,
        },
        page: Rect {
            x: 0,
            y: strip_height,
            w: page_width,
            h: page_height,
        },
        panel: Rect {
            x: page_width,
            y: 0,
            w: panel_width,
            h: height,
        },
    }
}

fn full_layout(
    width: u32,
    height: u32,
    scale: f64,
    strip_height: u32,
    below_strip: u32,
) -> ShellLayout {
    let rail = to_physical(RAIL_WIDTH, scale).min(width);
    ShellLayout {
        tab_strip: Rect {
            x: rail,
            y: 0,
            w: width.saturating_sub(rail),
            h: strip_height,
        },
        page: Rect {
            x: rail,
            y: strip_height,
            w: 0,
            h: below_strip,
        },
        panel: Rect {
            x: 0,
            y: 0,
            w: width,
            h: height,
        },
    }
}

fn to_physical(logical: f64, scale: f64) -> u32 {
    (logical * scale).round() as u32
}
