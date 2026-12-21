use agentic_core::pet::placement::{Extent, Point, WorkArea};

#[cfg(test)]
mod tests;

pub fn scaled_extent(extent: Extent, scale: f64) -> Extent {
    Extent {
        width: scaled_length(extent.width, scale),
        height: scaled_length(extent.height, scale),
    }
}

fn scaled_length(length: u32, scale: f64) -> u32 {
    (f64::from(length) * scale).round() as u32
}

pub fn scaled_distance(distance: f64, scale: f64) -> i32 {
    (distance * scale).round() as i32
}

pub fn anchored_origin(origin: Point, old: Extent, new: Extent) -> Point {
    Point {
        x: origin.x + signed(old.width) - signed(new.width),
        y: origin.y + signed(old.height) - signed(new.height),
    }
}

fn signed(length: u32) -> i32 {
    i32::try_from(length).unwrap_or(i32::MAX)
}

pub fn work_area_of(position: Point, size: Extent) -> WorkArea {
    WorkArea {
        origin: position,
        extent: size,
    }
}

pub fn drag_target(origin: Point, dx: f64, dy: f64, scale: f64) -> Point {
    Point {
        x: origin.x + scaled_distance(dx, scale),
        y: origin.y + scaled_distance(dy, scale),
    }
}
