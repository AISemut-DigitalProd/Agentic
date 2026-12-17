const BLACK_VALUE: f32 = 0.18;
const GRAY_SATURATION: f32 = 0.15;
const WHITE_VALUE: f32 = 0.9;
const LIGHT_GRAY_VALUE: f32 = 0.65;
const GRAY_VALUE: f32 = 0.35;
const LIGHT_SATURATION: f32 = 0.35;
const LIGHT_VALUE: f32 = 0.8;
const DARK_VALUE: f32 = 0.45;
const BROWN_VALUE: f32 = 0.6;
const WARM_HUES: [&str; 2] = ["orange", "yellow"];
const HUES: [(f32, &str); 9] = [
    (15.0, "red"),
    (40.0, "orange"),
    (65.0, "yellow"),
    (165.0, "green"),
    (195.0, "cyan"),
    (255.0, "blue"),
    (290.0, "purple"),
    (345.0, "pink"),
    (360.0, "red"),
];

pub fn color_name([red, green, blue]: [u8; 3]) -> String {
    let (hue, saturation, value) = hsv(red, green, blue);
    if value < BLACK_VALUE {
        return "black".into();
    }
    if saturation < GRAY_SATURATION {
        return gray_name(value).into();
    }
    let base = HUES
        .iter()
        .find(|(limit, _)| hue < *limit)
        .map_or("red", |(_, name)| name);
    if saturation < LIGHT_SATURATION && value > LIGHT_VALUE {
        return format!("light {base}");
    }
    if WARM_HUES.contains(&base) && value < BROWN_VALUE {
        return "brown".into();
    }
    if value < DARK_VALUE {
        return format!("dark {base}");
    }
    base.into()
}

fn gray_name(value: f32) -> &'static str {
    if value > WHITE_VALUE {
        "white"
    } else if value > LIGHT_GRAY_VALUE {
        "light gray"
    } else if value > GRAY_VALUE {
        "gray"
    } else {
        "dark gray"
    }
}

fn hsv(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let [r, g, b] = [red, green, blue].map(|channel| f32::from(channel) / 255.0);
    let max = r.max(g).max(b);
    let delta = max - r.min(g).min(b);
    let saturation = if max > 0.0 { delta / max } else { 0.0 };
    if delta == 0.0 {
        return (0.0, saturation, max);
    }
    let sector = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    (sector * 60.0, saturation, max)
}
