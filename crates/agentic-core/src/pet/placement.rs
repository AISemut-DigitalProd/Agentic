use serde::{Deserialize, Serialize};

pub const DEFAULT_HOME_X: f64 = 0.92;
pub const DEFAULT_HOME_Y: f64 = 0.88;
const MIN_UNIT: f64 = 0.0;
const MAX_UNIT: f64 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub origin: Point,
    pub extent: Extent,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Home {
    pub x: f64,
    pub y: f64,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            x: DEFAULT_HOME_X,
            y: DEFAULT_HOME_Y,
        }
    }
}

impl Home {
    pub fn sanitized(self) -> Self {
        Self {
            x: unit_or(self.x, DEFAULT_HOME_X),
            y: unit_or(self.y, DEFAULT_HOME_Y),
        }
    }
}

fn unit_or(value: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        return value.clamp(MIN_UNIT, MAX_UNIT);
    }
    fallback
}

fn free_span(total: u32, used: u32) -> i32 {
    i32::try_from(total.saturating_sub(used)).unwrap_or(i32::MAX)
}

fn axis_to_unit(offset: i32, span: i32) -> f64 {
    if span <= 0 {
        return MIN_UNIT;
    }
    (f64::from(offset) / f64::from(span)).clamp(MIN_UNIT, MAX_UNIT)
}

pub fn home_to_point(home: Home, area: WorkArea, size: Extent) -> Point {
    let home = home.sanitized();
    let span_x = free_span(area.extent.width, size.width);
    let span_y = free_span(area.extent.height, size.height);
    Point {
        x: area.origin.x + (home.x * f64::from(span_x)).round() as i32,
        y: area.origin.y + (home.y * f64::from(span_y)).round() as i32,
    }
}

pub fn point_to_home(point: Point, area: WorkArea, size: Extent) -> Home {
    let span_x = free_span(area.extent.width, size.width);
    let span_y = free_span(area.extent.height, size.height);
    Home {
        x: axis_to_unit(point.x - area.origin.x, span_x),
        y: axis_to_unit(point.y - area.origin.y, span_y),
    }
}

pub fn clamp_point(point: Point, area: WorkArea, size: Extent) -> Point {
    let span_x = free_span(area.extent.width, size.width);
    let span_y = free_span(area.extent.height, size.height);
    Point {
        x: point.x.clamp(area.origin.x, area.origin.x + span_x),
        y: point.y.clamp(area.origin.y, area.origin.y + span_y),
    }
}
