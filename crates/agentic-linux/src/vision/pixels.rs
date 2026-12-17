use std::io::Cursor;

use png::{ColorType, Decoder, Transformations};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Pixels {
    pub fn from_rgb(width: u32, height: u32, rgb: Vec<u8>) -> Result<Self, String> {
        if rgb.len() != (width as usize) * (height as usize) * 3 {
            return Err("RGB buffer does not match the image size.".into());
        }
        Ok(Self { width, height, rgb })
    }

    pub fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let index = ((y as usize) * (self.width as usize) + x as usize) * 3;
        [self.rgb[index], self.rgb[index + 1], self.rgb[index + 2]]
    }
}

pub fn decode_png(bytes: &[u8]) -> Result<Pixels, String> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let size = reader
        .output_buffer_size()
        .ok_or("PNG is too large to decode.")?;
    let mut buffer = vec![0; size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| error.to_string())?;
    let channels = match info.color_type {
        ColorType::Grayscale => 1,
        ColorType::GrayscaleAlpha => 2,
        ColorType::Rgb => 3,
        ColorType::Rgba => 4,
        ColorType::Indexed => return Err("Indexed PNG was not expanded.".into()),
    };
    let rgb = buffer[..info.line_size * info.height as usize]
        .chunks(info.line_size)
        .flat_map(|line| line.chunks(channels).take(info.width as usize))
        .flat_map(|pixel| to_rgb(pixel, channels))
        .collect();
    Pixels::from_rgb(info.width, info.height, rgb)
}

fn to_rgb(pixel: &[u8], channels: usize) -> [u8; 3] {
    if channels < 3 {
        [pixel[0]; 3]
    } else {
        [pixel[0], pixel[1], pixel[2]]
    }
}
