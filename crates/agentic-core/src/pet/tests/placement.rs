use crate::pet::SizeMode;
use crate::pet::placement::{
    DEFAULT_HOME_X, Extent, Home, Point, WorkArea, clamp_point, home_to_point, point_to_home,
};
use crate::pet::wander::{WANDER_RADIUS_PX, next_unit, roll_target, step_toward, wander_target};

const AREA: WorkArea = WorkArea {
    origin: Point { x: 100, y: 50 },
    extent: Extent {
        width: 1100,
        height: 750,
    },
};
const PET: Extent = Extent {
    width: 200,
    height: 150,
};

#[test]
fn home_corners_map_to_work_area_edges() {
    let top_left = home_to_point(Home { x: 0.0, y: 0.0 }, AREA, PET);
    let bottom_right = home_to_point(Home { x: 1.0, y: 1.0 }, AREA, PET);
    assert_eq!(top_left, Point { x: 100, y: 50 });
    assert_eq!(bottom_right, Point { x: 1000, y: 650 });
}

#[test]
fn point_round_trips_through_normalised_home() {
    let point = Point { x: 400, y: 300 };
    let home = point_to_home(point, AREA, PET);
    assert_eq!(home_to_point(home, AREA, PET), point);
}

#[test]
fn out_of_range_points_clamp_into_unit_square() {
    let far = point_to_home(Point { x: -5000, y: 9000 }, AREA, PET);
    assert_eq!(far, Home { x: 0.0, y: 1.0 });
}

#[test]
fn invalid_home_falls_back_or_clamps() {
    let broken = Home {
        x: f64::NAN,
        y: 4.0,
    };
    let fixed = broken.sanitized();
    assert_eq!(fixed.x, DEFAULT_HOME_X);
    assert_eq!(fixed.y, 1.0);
}

#[test]
fn clamp_keeps_pet_inside_area() {
    let point = clamp_point(Point { x: 5000, y: -5000 }, AREA, PET);
    assert_eq!(point, Point { x: 1000, y: 50 });
}

#[test]
fn pet_larger_than_area_pins_to_origin() {
    let tiny = WorkArea {
        origin: Point { x: 10, y: 10 },
        extent: Extent {
            width: 50,
            height: 50,
        },
    };
    let point = home_to_point(Home { x: 0.5, y: 0.5 }, tiny, PET);
    assert_eq!(point, Point { x: 10, y: 10 });
    assert_eq!(point_to_home(point, tiny, PET), Home { x: 0.0, y: 0.0 });
}

#[test]
fn wander_stays_near_home_and_inside_area() {
    let home = Point { x: 1000, y: 650 };
    let target = wander_target(home, AREA, PET, (1.0, 1.0), WANDER_RADIUS_PX);
    assert_eq!(target, home);
    let left = wander_target(home, AREA, PET, (0.0, 0.5), WANDER_RADIUS_PX);
    assert_eq!(
        left,
        Point {
            x: 1000 - WANDER_RADIUS_PX,
            y: 650
        }
    );
}

#[test]
fn step_toward_moves_by_at_most_the_step() {
    let next = step_toward(Point { x: 0, y: 0 }, Point { x: 10, y: -1 }, 3);
    assert_eq!(next, Point { x: 3, y: -1 });
    let arrived = step_toward(next, Point { x: 3, y: -1 }, 3);
    assert_eq!(arrived, Point { x: 3, y: -1 });
}

#[test]
fn next_unit_is_deterministic_and_in_range() {
    let (seed, first) = next_unit(0);
    let (_, second) = next_unit(seed);
    assert!((0.0..1.0).contains(&first));
    assert!((0.0..1.0).contains(&second));
    assert_eq!(next_unit(0).1, first);
}

#[test]
fn size_modes_parse_and_have_distinct_extents() {
    assert_eq!(SizeMode::parse("mini"), Some(SizeMode::Mini));
    assert_eq!(SizeMode::parse("huge"), None);
    assert!(SizeMode::Panel.extent().height > SizeMode::Idle.extent().height);
    assert!(SizeMode::Mini.extent().width < SizeMode::Idle.extent().width);
}

#[test]
fn rolled_target_is_deterministic_and_inside_area() {
    let home = home_to_point(Home { x: 0.5, y: 0.5 }, AREA, PET);
    let (seed, target) = roll_target(7, home, AREA, PET, WANDER_RADIUS_PX);
    let (_, repeat) = roll_target(7, home, AREA, PET, WANDER_RADIUS_PX);
    assert_eq!(target, repeat);
    assert_ne!(seed, 7);
    assert_eq!(target, clamp_point(target, AREA, PET));
}
