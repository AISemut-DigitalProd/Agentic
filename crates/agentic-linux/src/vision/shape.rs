const BAR_ASPECT: f32 = 4.0;
const SQUARE_TOLERANCE: f32 = 0.15;
const ROUND_TOLERANCE: f32 = 0.25;
const RECTANGLE_FILL: f32 = 0.9;
const ROUND_FILL: f32 = 0.66;
const TRIANGLE_FILL: f32 = 0.4;

pub fn shape_name(width: f32, height: f32, fill: f32) -> &'static str {
    let aspect = width / height.max(1.0);
    if (aspect >= BAR_ASPECT || aspect <= 1.0 / BAR_ASPECT) && fill >= ROUND_FILL {
        return "bar";
    }
    if fill >= RECTANGLE_FILL {
        return if (aspect - 1.0).abs() <= SQUARE_TOLERANCE {
            "square"
        } else {
            "rectangle"
        };
    }
    if fill >= ROUND_FILL {
        return if (aspect - 1.0).abs() <= ROUND_TOLERANCE {
            "circle"
        } else {
            "ellipse"
        };
    }
    if fill >= TRIANGLE_FILL {
        return "triangle";
    }
    "irregular shape"
}
