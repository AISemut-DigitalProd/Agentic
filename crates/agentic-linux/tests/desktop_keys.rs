use agentic_linux::desktop::{char_keysym, key_keysym, modifier_keysyms};

#[test]
fn named_keys_map_to_x_keysyms() {
    assert_eq!(key_keysym("Return"), Some(0xff0d));
    assert_eq!(key_keysym("enter"), Some(0xff0d));
    assert_eq!(key_keysym("esc"), Some(0xff1b));
    assert_eq!(key_keysym("backspace"), Some(0xff08));
    assert_eq!(key_keysym("forwarddelete"), Some(0xffff));
    assert_eq!(key_keysym("pagedown"), Some(0xff56));
    assert_eq!(key_keysym("left"), Some(0xff51));
    assert_eq!(key_keysym("space"), Some(0x20));
}

#[test]
fn function_letters_digits_and_punctuation_are_supported() {
    assert_eq!(key_keysym("f1"), Some(0xffbe));
    assert_eq!(key_keysym("F12"), Some(0xffc9));
    assert_eq!(key_keysym("f13"), None);
    assert_eq!(key_keysym("C"), Some(i32::from(b'c')));
    assert_eq!(key_keysym("7"), Some(i32::from(b'7')));
    assert_eq!(key_keysym("/"), Some(i32::from(b'/')));
}

#[test]
fn unknown_keys_are_rejected() {
    assert_eq!(key_keysym("hyperdrive"), None);
    assert_eq!(key_keysym(""), None);
}

#[test]
fn modifiers_map_cmd_to_control_and_skip_duplicates_and_unknowns() {
    let mods = ["cmd", "ctrl", "Shift", "option", "super", "banana"].map(String::from);
    assert_eq!(
        modifier_keysyms(&mods),
        vec![0xffe3, 0xffe1, 0xffe9, 0xffeb]
    );
}

#[test]
fn typed_characters_use_latin1_or_unicode_keysyms() {
    assert_eq!(char_keysym('a'), 0x61);
    assert_eq!(char_keysym('é'), 0xe9);
    assert_eq!(char_keysym('\n'), 0xff0d);
    assert_eq!(char_keysym('\t'), 0xff09);
    assert_eq!(char_keysym('€'), 0x0100_20ac);
}
