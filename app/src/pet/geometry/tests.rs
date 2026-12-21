use agentic_core::pet::placement::{Extent, Point};

use super::{anchored_origin, drag_target, scaled_distance, scaled_extent, work_area_of};

const SMALL: Extent = Extent {
    width: 96,
    height: 104,
};
const LARGE: Extent = Extent {
    width: 340,
    height: 560,
};

#[test]
fn extent_scales_with_display_factor() {
    let scaled = scaled_extent(SMALL, 1.5);
    assert_eq!(scaled.width, 144);
    assert_eq!(scaled.height, 156);
}

#[test]
fn distance_scales_and_rounds() {
    assert_eq!(scaled_distance(10.0, 2.0), 20);
    assert_eq!(scaled_distance(-3.4, 1.0), -3);
}

#[test]
fn growing_keeps_bottom_right_corner() {
    let origin = Point { x: 500, y: 400 };
    let grown = anchored_origin(origin, SMALL, LARGE);
    assert_eq!(grown, Point { x: 256, y: -56 });
    assert_eq!(anchored_origin(grown, LARGE, SMALL), origin);
}

#[test]
fn drag_moves_by_scaled_delta() {
    let target = drag_target(Point { x: 10, y: 20 }, 5.0, -4.0, 2.0);
    assert_eq!(target, Point { x: 20, y: 12 });
}

#[test]
fn work_area_keeps_position_and_size() {
    let area = work_area_of(Point { x: 3, y: 4 }, LARGE);
    assert_eq!(area.origin, Point { x: 3, y: 4 });
    assert_eq!(area.extent, LARGE);
}
