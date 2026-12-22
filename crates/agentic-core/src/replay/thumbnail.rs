pub const MAX_THUMBNAIL_WIDTH: u32 = 640;

pub trait Thumbnailer {
    fn jpeg_thumbnail(&self, image: &[u8], max_width: u32) -> Option<Vec<u8>>;
}
