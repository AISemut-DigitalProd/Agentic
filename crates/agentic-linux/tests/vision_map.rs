use agentic_linux::ocr::OcrLine;
use agentic_linux::vision::{
    NO_SHAPES, NOT_PNG, Pixels, VISUAL_MAP_HEADER, color_name, decode_png, describe_scene,
    see_image, shape_name,
};

const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [192, 57, 43];
const BLUE: [u8; 3] = [41, 98, 255];
const WIDTH: u32 = 480;
const HEIGHT: u32 = 240;

fn canvas(paint: impl Fn(u32, u32) -> [u8; 3]) -> Pixels {
    let rgb = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .flat_map(|(x, y)| paint(x, y))
        .collect();
    Pixels::from_rgb(WIDTH, HEIGHT, rgb).unwrap()
}

fn in_circle(x: u32, y: u32, center: (u32, u32), radius: u32) -> bool {
    let dx = f64::from(x) - f64::from(center.0);
    let dy = f64::from(y) - f64::from(center.1);
    dx.hypot(dy) <= f64::from(radius)
}

fn word(text: &str, left: i32, top: i32, right: i32, bottom: i32) -> OcrLine {
    OcrLine {
        text: text.into(),
        left,
        top,
        right,
        bottom,
    }
}

fn center_of(map: &str, prefix: &str) -> (i64, i64) {
    let line = map.lines().find(|line| line.starts_with(prefix)).unwrap();
    let inner = &line[line.find("center (").unwrap() + 8..line.find(')').unwrap()];
    let (x, y) = inner.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn red_go_target() -> Pixels {
    canvas(|x, y| {
        let in_text = (330..350).contains(&x) && (143..157).contains(&y);
        if in_circle(x, y, (340, 150), 36) && !in_text {
            RED
        } else {
            WHITE
        }
    })
}

#[test]
fn finds_the_red_go_circle_with_a_clickable_center() {
    let lines = [word("GO", 330, 143, 350, 157)];
    let map = describe_scene(&red_go_target(), &lines, 1.0);
    assert!(map.starts_with(VISUAL_MAP_HEADER));
    let (x, y) = center_of(&map, "- red circle");
    assert!((x - 340).abs() <= 3 && (y - 150).abs() <= 3, "{map}");
    assert!(map.contains("text \"GO\""), "{map}");
}

#[test]
fn scales_coordinates_from_device_pixels_to_viewport_pixels() {
    let map = describe_scene(&red_go_target(), &[], 2.0);
    let (x, y) = center_of(&map, "- red circle");
    assert!((x - 170).abs() <= 2 && (y - 75).abs() <= 2, "{map}");
}

#[test]
fn a_button_with_text_holes_is_still_a_rectangle() {
    let button = canvas(|x, y| {
        let inside = (40..200).contains(&x) && (60..110).contains(&y);
        let label = (90..150).contains(&x) && (78..92).contains(&y);
        if inside && !label { BLUE } else { WHITE }
    });
    let map = describe_scene(&button, &[word("Send", 90, 78, 150, 92)], 1.0);
    assert!(map.contains("- blue rectangle center"), "{map}");
    assert!(map.contains("text \"Send\""), "{map}");
}

#[test]
fn reports_layout_grid_even_without_shapes() {
    let map = describe_scene(&canvas(|_, _| WHITE), &[], 1.0);
    assert!(map.contains(NO_SHAPES));
    assert!(map.contains("row 1: white x8"));
    assert!(map.contains("row 6: white x8"));
}

#[test]
fn names_common_colors() {
    assert_eq!(color_name(RED), "red");
    assert_eq!(color_name(BLUE), "blue");
    assert_eq!(color_name([20, 20, 20]), "black");
    assert_eq!(color_name([250, 250, 250]), "white");
    assert_eq!(color_name([128, 128, 128]), "gray");
    assert_eq!(color_name([120, 70, 20]), "brown");
    assert_eq!(color_name([200, 220, 255]), "light blue");
}

#[test]
fn guesses_shapes_from_fill_and_aspect() {
    assert_eq!(shape_name(10.0, 10.0, 1.0), "square");
    assert_eq!(shape_name(20.0, 10.0, 0.97), "rectangle");
    assert_eq!(shape_name(10.0, 10.0, 0.78), "circle");
    assert_eq!(shape_name(20.0, 10.0, 0.78), "ellipse");
    assert_eq!(shape_name(10.0, 10.0, 0.5), "triangle");
    assert_eq!(shape_name(40.0, 4.0, 1.0), "bar");
}

fn encode(width: u32, height: u32, color: png::ColorType, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(data).unwrap();
    }
    bytes
}

#[test]
fn decodes_rgba_png_into_rgb_pixels() {
    let bytes = encode(
        2,
        1,
        png::ColorType::Rgba,
        &[255, 0, 0, 255, 0, 0, 255, 128],
    );
    let pixels = decode_png(&bytes).unwrap();
    assert_eq!((pixels.width, pixels.height), (2, 1));
    assert_eq!(pixels.at(0, 0), [255, 0, 0]);
    assert_eq!(pixels.at(1, 0), [0, 0, 255]);
    assert!(decode_png(b"not a png").is_err());
}

#[test]
fn see_image_maps_a_png_file_and_falls_back_to_text_for_other_files() {
    let dir = tempfile::TempDir::new().unwrap();
    let target = red_go_target();
    let png_path = dir.path().join("target.png");
    std::fs::write(
        &png_path,
        encode(WIDTH, HEIGHT, png::ColorType::Rgb, &target.rgb),
    )
    .unwrap();
    let map = see_image(&png_path, 1.0).unwrap();
    assert!(map.contains(VISUAL_MAP_HEADER), "{map}");
    assert!(map.contains("- red circle center"), "{map}");
    let text_path = dir.path().join("notes.txt");
    std::fs::write(&text_path, "plain").unwrap();
    match see_image(&text_path, 1.0) {
        Ok(text) => assert!(text.ends_with(NOT_PNG)),
        Err(error) => assert!(!error.is_empty()),
    }
}
