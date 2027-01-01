#![cfg(target_os = "linux")]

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
const MARK_COLOR: u32 = 0xffcc_00ff;
const MARK_SIZE: i32 = 40;
const JPEG_MAGIC: [u8; 2] = [0xFF, 0xD8];
const PNG_FORMAT: &str = "png";

fn solid(width: i32, height: i32, color: u32) -> Pixbuf {
    let pixbuf = Pixbuf::new(Colorspace::Rgb, false, BITS_PER_SAMPLE, width, height).unwrap();
    pixbuf.fill(color);
    pixbuf
}

fn encode(pixbuf: &Pixbuf) -> Vec<u8> {
    pixbuf.save_to_bufferv(PNG_FORMAT, &[]).unwrap()
}

fn png(width: i32, height: i32) -> Vec<u8> {
    let pixbuf = solid(width, height, FILL_COLOR);
    let mark = solid(MARK_SIZE, MARK_SIZE, MARK_COLOR);
    mark.copy_area(0, 0, MARK_SIZE, MARK_SIZE, &pixbuf, 0, 0);
    encode(&pixbuf)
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

#[test]
fn blank_screenshots_yield_no_thumbnail() {
    let blank = encode(&solid(WIDE_WIDTH, WIDE_HEIGHT, FILL_COLOR));
    assert!(
        PixbufThumbnailer
            .jpeg_thumbnail(&blank, MAX_THUMBNAIL_WIDTH)
            .is_none()
    );
}
