pub const UNKNOWN_KEY_HINT: &str = "Use letters, digits, return, tab, space, esc, arrows, home, end, pageup, pagedown, delete, f1..f12.";

const RETURN: i32 = 0xff0d;
const TAB: i32 = 0xff09;
const BACKSPACE: i32 = 0xff08;
const ESCAPE: i32 = 0xff1b;
const HOME: i32 = 0xff50;
const LEFT: i32 = 0xff51;
const UP: i32 = 0xff52;
const RIGHT: i32 = 0xff53;
const DOWN: i32 = 0xff54;
const PAGE_UP: i32 = 0xff55;
const PAGE_DOWN: i32 = 0xff56;
const END: i32 = 0xff57;
const FORWARD_DELETE: i32 = 0xffff;
const F1: i32 = 0xffbe;
const FUNCTION_KEYS: u32 = 12;
const SHIFT: i32 = 0xffe1;
const CONTROL: i32 = 0xffe3;
const ALT: i32 = 0xffe9;
const SUPER: i32 = 0xffeb;
const LATIN1_LAST: u32 = 0xff;
const UNICODE_KEYSYM_BASE: u32 = 0x0100_0000;
const FIRST_PRINTABLE: u32 = 0x20;

pub fn key_keysym(name: &str) -> Option<i32> {
    let name = name.trim().to_ascii_lowercase();
    let named = match name.as_str() {
        "return" | "enter" => RETURN,
        "tab" => TAB,
        "space" => i32::from(b' '),
        "delete" | "backspace" => BACKSPACE,
        "escape" | "esc" => ESCAPE,
        "left" => LEFT,
        "right" => RIGHT,
        "down" => DOWN,
        "up" => UP,
        "home" => HOME,
        "end" => END,
        "pageup" => PAGE_UP,
        "pagedown" => PAGE_DOWN,
        "forwarddelete" => FORWARD_DELETE,
        other => return function_key(other).or_else(|| single_ascii(other)),
    };
    Some(named)
}

pub fn modifier_keysyms(mods: &[String]) -> Vec<i32> {
    let mut out = Vec::new();
    for name in mods {
        let keysym = match name.trim().to_ascii_lowercase().as_str() {
            "cmd" | "command" | "ctrl" | "control" => CONTROL,
            "meta" | "super" | "win" => SUPER,
            "shift" => SHIFT,
            "alt" | "opt" | "option" => ALT,
            _ => continue,
        };
        if !out.contains(&keysym) {
            out.push(keysym);
        }
    }
    out
}

pub fn char_keysym(character: char) -> i32 {
    let code = u32::from(character);
    let keysym = match character {
        '\n' | '\r' => return RETURN,
        '\t' => return TAB,
        _ if (FIRST_PRINTABLE..=LATIN1_LAST).contains(&code) => code,
        _ => UNICODE_KEYSYM_BASE + code,
    };
    keysym as i32
}

fn function_key(name: &str) -> Option<i32> {
    let number: u32 = name.strip_prefix('f')?.parse().ok()?;
    (1..=FUNCTION_KEYS)
        .contains(&number)
        .then(|| F1 + (number - 1) as i32)
}

fn single_ascii(name: &str) -> Option<i32> {
    let mut chars = name.chars();
    let character = chars.next()?;
    let printable = chars.next().is_none() && character.is_ascii_graphic();
    printable.then(|| i32::from(character as u8))
}
