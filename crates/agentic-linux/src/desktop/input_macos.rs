use std::ffi::c_void;
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use super::control::DesktopControl;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

const CG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
const CG_EVENT_LEFT_MOUSE_UP: u32 = 2;
const CG_EVENT_MOUSE_MOVED: u32 = 5;
const CG_MOUSE_BUTTON_LEFT: u32 = 0;
const CG_HID_EVENT_TAP: u32 = 0;
const CG_SCROLL_UNIT_LINE: u32 = 1;
const CG_MOUSE_EVENT_CLICK_STATE: u32 = 1;
const FLAG_SHIFT: u64 = 1 << 17;
const FLAG_CTRL: u64 = 1 << 18;
const FLAG_ALT: u64 = 1 << 19;
const FLAG_CMD: u64 = 1 << 20;
const KEY_V: u16 = 9;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateMouseEvent(src: *const c_void, kind: u32, pos: CGPoint, btn: u32) -> *mut c_void;
    fn CGEventCreateKeyboardEvent(src: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventCreateScrollWheelEvent(src: *const c_void, unit: u32, count: u32, dy: i32) -> *mut c_void;
    fn CGEventSetIntegerValueField(event: *mut c_void, field: u32, value: i64);
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
    fn CGPreflightScreenCaptureAccess() -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: *mut c_void);
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

pub fn macos_permissions() -> (bool, bool) {
    unsafe { (AXIsProcessTrusted(), CGPreflightScreenCaptureAccess()) }
}

fn post_event(event: *mut c_void) {
    if event.is_null() {
        return;
    }
    unsafe {
        CGEventPost(CG_HID_EVENT_TAP, event);
        CFRelease(event);
    }
}

fn post_mouse(kind: u32, x: f64, y: f64, click_state: i64) {
    unsafe {
        let ev = CGEventCreateMouseEvent(std::ptr::null(), kind, CGPoint { x, y }, CG_MOUSE_BUTTON_LEFT);
        if !ev.is_null() {
            if click_state > 1 {
                CGEventSetIntegerValueField(ev, CG_MOUSE_EVENT_CLICK_STATE, click_state);
            }
            CGEventPost(CG_HID_EVENT_TAP, ev);
            CFRelease(ev);
        }
    }
}

fn post_key(keycode: u16, flags: u64) {
    for down in [true, false] {
        unsafe {
            let ev = CGEventCreateKeyboardEvent(std::ptr::null(), keycode, down);
            if !ev.is_null() {
                CGEventSetFlags(ev, flags);
                CGEventPost(CG_HID_EVENT_TAP, ev);
                CFRelease(ev);
            }
        }
        thread::sleep(Duration::from_millis(16));
    }
}

fn modifier_flags(mods: &[String]) -> u64 {
    let mut flags = 0u64;
    for raw in mods {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cmd" | "command" | "meta" | "super" => flags |= FLAG_CMD,
            "shift" => flags |= FLAG_SHIFT,
            "alt" | "opt" | "option" => flags |= FLAG_ALT,
            "ctrl" | "control" => flags |= FLAG_CTRL,
            _ => {}
        }
    }
    flags
}

const MAC_KEYS: &[(i32, u16)] = &[
    (0xff0d, 36), (0xff09, 48), (0x0020, 49), (0xff08, 51), (0xff1b, 53), (0xffff, 117),
    (0xff51, 123), (0xff53, 124), (0xff54, 125), (0xff52, 126), (0xff50, 115), (0xff57, 119),
    (0xff55, 116), (0xff56, 121), (0x61, 0), (0x73, 1), (0x64, 2), (0x66, 3), (0x68, 4),
    (0x67, 5), (0x7a, 6), (0x78, 7), (0x63, 8), (0x76, 9), (0x62, 11), (0x71, 12), (0x77, 13),
    (0x65, 14), (0x72, 15), (0x79, 16), (0x74, 17), (0x31, 18), (0x32, 19), (0x33, 20),
    (0x34, 21), (0x36, 22), (0x35, 23), (0x3d, 24), (0x39, 25), (0x37, 26), (0x2d, 27),
    (0x38, 28), (0x30, 29), (0x6f, 31), (0x75, 32), (0x69, 34), (0x70, 35), (0x6c, 37),
    (0x6a, 38), (0x6b, 40), (0x6e, 45), (0x6d, 46), (0x2c, 43), (0x2f, 44), (0x2e, 47),
];

fn keysym_to_mac_keycode(keysym: i32) -> Option<u16> {
    let lower = if (0x41..=0x5a).contains(&keysym) { keysym + 0x20 } else { keysym };
    MAC_KEYS.iter().find(|(sym, _)| *sym == lower).map(|(_, code)| *code)
}

fn pbcopy(text: &str) -> Result<(), String> {
    let mut child = Command::new("/usr/bin/pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    child.wait().map_err(|e| e.to_string())?;
    Ok(())
}

fn pbpaste() -> Option<String> {
    let out = Command::new("/usr/bin/pbpaste").output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

impl DesktopControl {
    pub async fn move_to(&self, x: f64, y: f64) -> Result<(), String> {
        post_mouse(CG_EVENT_MOUSE_MOVED, x, y, 1);
        Ok(())
    }

    pub async fn click(&self, x: f64, y: f64, double: bool) -> Result<(), String> {
        post_mouse(CG_EVENT_MOUSE_MOVED, x, y, 1);
        thread::sleep(Duration::from_millis(12));
        post_mouse(CG_EVENT_LEFT_MOUSE_DOWN, x, y, 1);
        post_mouse(CG_EVENT_LEFT_MOUSE_UP, x, y, 1);
        if double {
            thread::sleep(Duration::from_millis(35));
            post_mouse(CG_EVENT_LEFT_MOUSE_DOWN, x, y, 2);
            post_mouse(CG_EVENT_LEFT_MOUSE_UP, x, y, 2);
        }
        Ok(())
    }

    pub async fn type_text(&self, text: &str) -> Result<(), String> {
        self.paste_text(text, true).await.map(|_| ())
    }

    pub async fn paste_text(&self, text: &str, restore: bool) -> Result<bool, String> {
        let prev = restore.then(pbpaste).flatten();
        pbcopy(text)?;
        post_key(KEY_V, FLAG_CMD);
        thread::sleep(Duration::from_millis(140));
        if let Some(old) = prev {
            let _ = pbcopy(&old);
        }
        Ok(true)
    }

    pub async fn key(&self, keysym: i32, mods: &[String]) -> Result<(), String> {
        let Some(code) = keysym_to_mac_keycode(keysym) else {
            return Err(format!("Unsupported macOS keysym: 0x{keysym:x}"));
        };
        post_key(code, modifier_flags(mods));
        Ok(())
    }

    pub async fn scroll(&self, dy: i32) -> Result<(), String> {
        unsafe {
            let ev = CGEventCreateScrollWheelEvent(std::ptr::null(), CG_SCROLL_UNIT_LINE, 1, dy);
            post_event(ev);
        }
        Ok(())
    }
}
