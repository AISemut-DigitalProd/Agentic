use super::placement::{Extent, Point, WorkArea, clamp_point};

pub const WANDER_RADIUS_PX: i32 = 140;
const SHIFT_A: u32 = 13;
const SHIFT_B: u32 = 7;
const SHIFT_C: u32 = 17;
const UNIT_BITS: u32 = 53;
const FALLBACK_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const CENTER: f64 = 0.5;

pub fn next_unit(seed: u64) -> (u64, f64) {
    let mut value = if seed == 0 { FALLBACK_SEED } else { seed };
    value ^= value << SHIFT_A;
    value ^= value >> SHIFT_B;
    value ^= value << SHIFT_C;
    let unit = (value >> (u64::BITS - UNIT_BITS)) as f64 / (1u64 << UNIT_BITS) as f64;
    (value, unit)
}

fn centered_offset(unit: f64, radius: i32) -> i32 {
    ((unit - CENTER) * 2.0 * f64::from(radius)).round() as i32
}

pub fn wander_target(
    home: Point,
    area: WorkArea,
    size: Extent,
    rolls: (f64, f64),
    radius: i32,
) -> Point {
    let candidate = Point {
        x: home.x + centered_offset(rolls.0, radius),
        y: home.y + centered_offset(rolls.1, radius),
    };
    clamp_point(candidate, area, size)
}

fn approach(current: i32, target: i32, step: i32) -> i32 {
    current + (target - current).clamp(-step, step)
}

pub fn step_toward(current: Point, target: Point, step: i32) -> Point {
    Point {
        x: approach(current.x, target.x, step),
        y: approach(current.y, target.y, step),
    }
}

pub fn roll_target(
    seed: u64,
    home: Point,
    area: WorkArea,
    size: Extent,
    radius: i32,
) -> (u64, Point) {
    let (seed, horizontal) = next_unit(seed);
    let (seed, vertical) = next_unit(seed);
    let target = wander_target(home, area, size, (horizontal, vertical), radius);
    (seed, target)
}
