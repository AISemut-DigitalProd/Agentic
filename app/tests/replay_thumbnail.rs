use agentic_core::replay::{MAX_THUMBNAIL_WIDTH, Thumbnailer};
use app::agent_host::replay_setup::PixbufThumbnailer;
use gtk::gdk_pixbuf::prelude::PixbufLoaderExt;
use gtk::gdk_pixbuf::{Colorspace, Pixbuf, PixbufLoader};

const WIDE_WIDTH: i32 = 1600;
const WIDE_HEIGHT: i32 = 900;
const SCALED_HEIGHT: i32 = 360;
const SMALL_WIDTH: i32 = 200;
const SMALL_HEIGHT: i32 = 100;
const BITS_PER_SAMPLE: i32 = 8;
const FILL_COLOR: u32 = 0x3366_99ff;
const JPEG_MAGIC: [u8; 2] = [0xFF, 0xD8];
const PNG_FORMAT: &str = "png";

fn png(width: i32, height: i32) -> Vec<u8> {
    let pixbuf = Pixbuf::new(Colorspace::Rgb, false, BITS_PER_SAMPLE, width, height).unwrap();
    pixbuf.fill(FILL_COLOR);
    pixbuf.save_to_bufferv(PNG_FORMAT, &[]).unwrap()
}

fn decoded_size(jpeg: &[u8]) -> (i32, i32) {
    let loader = PixbufLoader::new();
    loader.write(jpeg).unwrap();
    loader.close().unwrap();
    let pixbuf = loader.pixbuf().unwrap();
    (pixbuf.width(), pixbuf.height())
}

#[test]
fn wide_screenshots_are_downscaled_to_the_maximum_width() {
    let jpeg = PixbufThumbnailer
        .jpeg_thumbnail(&png(WIDE_WIDTH, WIDE_HEIGHT), MAX_THUMBNAIL_WIDTH)
        .unwrap();
    assert_eq!(jpeg[..2], JPEG_MAGIC);
    assert_eq!(
        decoded_size(&jpeg),
        (MAX_THUMBNAIL_WIDTH as i32, SCALED_HEIGHT)
    );
}

#[test]
fn small_screenshots_keep_their_size() {
    let jpeg = PixbufThumbnailer
        .jpeg_thumbnail(&png(SMALL_WIDTH, SMALL_HEIGHT), MAX_THUMBNAIL_WIDTH)
        .unwrap();
    assert_eq!(decoded_size(&jpeg), (SMALL_WIDTH, SMALL_HEIGHT));
}

#[test]
fn undecodable_input_yields_no_thumbnail() {
    assert!(
        PixbufThumbnailer
            .jpeg_thumbnail(b"not an image", MAX_THUMBNAIL_WIDTH)
            .is_none()
    );
}
