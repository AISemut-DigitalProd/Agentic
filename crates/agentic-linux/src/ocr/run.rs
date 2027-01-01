use std::path::Path;
use std::process::{Command, Stdio};

use super::tsv::{OcrLine, parse_tsv};

pub const TESSERACT: &str = "tesseract";
#[cfg(target_os = "macos")]
pub const TESSERACT_MISSING: &str =
    "OCR needs tesseract. Ask the user to install it: brew install tesseract";
#[cfg(not(target_os = "macos"))]
pub const TESSERACT_MISSING: &str =
    "OCR needs tesseract. Ask the user to install it: sudo apt install tesseract-ocr";
const LANGUAGE: &str = "eng";

pub fn recognize(image: &Path) -> Result<Vec<OcrLine>, String> {
    let output = Command::new(TESSERACT)
        .arg(image)
        .args(["stdout", "-l", LANGUAGE, "tsv"])
        .stdin(Stdio::null())
        .output();
    #[cfg(target_os = "macos")]
    if output
        .as_ref()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        return vision(image);
    }
    let output = output.map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => TESSERACT_MISSING.to_string(),
        _ => format!("Could not start Tesseract: {e}"),
    })?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(parse_tsv(&String::from_utf8_lossy(&output.stdout)))
}

#[cfg(target_os = "macos")]
fn vision(image: &Path) -> Result<Vec<OcrLine>, String> {
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::os::unix::ffi::OsStrExt;
    type Emit = unsafe extern "C" fn(*mut c_void, *const c_char, i32, i32, i32, i32);
    unsafe extern "C" {
        fn mochi_vision_text(path: *const c_char, context: *mut c_void, emit: Emit) -> i32;
    }
    unsafe extern "C" fn emit(
        context: *mut c_void,
        text: *const c_char,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    ) {
        // SAFETY: Vision calls us synchronously with a valid string and the supplied Vec.
        let lines = unsafe { &mut *context.cast::<Vec<OcrLine>>() };
        let text = unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned();
        lines.push(OcrLine {
            text,
            left,
            top,
            right,
            bottom,
        });
    }
    let path = CString::new(image.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let mut lines = Vec::<OcrLine>::new();
    // SAFETY: both pointers live until all callbacks have returned.
    if unsafe { mochi_vision_text(path.as_ptr(), (&raw mut lines).cast(), emit) } == 0 {
        return Err("Apple Vision could not read the image".into());
    }
    lines.sort_by_key(|line| (line.top, line.left));
    Ok(lines)
}
