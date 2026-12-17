const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
const WIDTH_AT: usize = 16;
const HEIGHT_AT: usize = 20;
const HEADER_END: usize = 24;

pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < HEADER_END || bytes[..SIGNATURE.len()] != SIGNATURE {
        return None;
    }
    let read =
        |at: usize| -> Option<u32> { Some(u32::from_be_bytes(bytes[at..at + 4].try_into().ok()?)) };
    Some((read(WIDTH_AT)?, read(HEIGHT_AT)?))
}
