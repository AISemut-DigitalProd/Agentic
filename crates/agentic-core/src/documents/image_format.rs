const JPEG_MAGIC: [u8; 3] = [0xFF, 0xD8, 0xFF];
const RIFF_MAGIC: &[u8] = b"RIFF";
const WEBP_MAGIC: &[u8] = b"WEBP";
const WEBP_MAGIC_OFFSET: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageFormat {
    pub extension: &'static str,
    pub mime: &'static str,
}

const JPEG: ImageFormat = ImageFormat {
    extension: "jpg",
    mime: "image/jpeg",
};
const WEBP: ImageFormat = ImageFormat {
    extension: "webp",
    mime: "image/webp",
};
const PNG: ImageFormat = ImageFormat {
    extension: "png",
    mime: "image/png",
};

fn is_webp(bytes: &[u8]) -> bool {
    bytes.starts_with(RIFF_MAGIC)
        && bytes
            .get(WEBP_MAGIC_OFFSET..WEBP_MAGIC_OFFSET + WEBP_MAGIC.len())
            .is_some_and(|tag| tag == WEBP_MAGIC)
}

pub fn image_format(bytes: &[u8]) -> ImageFormat {
    if bytes.starts_with(&JPEG_MAGIC) {
        return JPEG;
    }
    if is_webp(bytes) {
        return WEBP;
    }
    PNG
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_jpeg_webp_and_defaults_to_png() {
        assert_eq!(image_format(&[0xFF, 0xD8, 0xFF, 0x00]), JPEG);
        assert_eq!(image_format(b"RIFF\x10\x00\x00\x00WEBPVP8 "), WEBP);
        assert_eq!(image_format(b"RIFF\x10\x00\x00\x00WAVE"), PNG);
        assert_eq!(image_format(b"\x89PNG"), PNG);
    }
}
