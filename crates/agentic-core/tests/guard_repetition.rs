use agentic_core::guard::{MIN_REPETITION_CHARS, trim_repetition};

const PREFIX: &str = "Ringkasan halaman berikut:\n";
const PHRASE: &str =
    "Saya akan mengklik tombol simpan sekarang juga agar perubahan tersimpan aman. ";
const MULTIBYTE_PHRASE: &str =
    "Café 🙂 membuka menu pengaturan lalu menutupnya lagi dengan hati-hati sekali. ";
const PHRASE_REPEATS: usize = 20;
const DISTINCT_SENTENCES: usize = 40;
const TWICE: usize = 2;

fn distinct_prose() -> String {
    (0..DISTINCT_SENTENCES)
        .map(|index| format!("kalimat nomor {index} berbeda dari yang lain. "))
        .collect()
}

#[test]
fn short_text_is_left_alone() {
    let text = PHRASE.repeat(TWICE);
    assert!(text.chars().count() < MIN_REPETITION_CHARS);
    assert_eq!(trim_repetition(&text), None);
}

#[test]
fn long_distinct_prose_is_left_alone() {
    let text = distinct_prose();
    assert!(text.chars().count() >= MIN_REPETITION_CHARS);
    assert_eq!(trim_repetition(&text), None);
}

#[test]
fn repeated_phrase_is_cut_after_its_first_occurrence() {
    let text = format!("{PREFIX}{}", PHRASE.repeat(PHRASE_REPEATS));
    let expected = format!("{PREFIX}{}", PHRASE.trim_end());
    assert_eq!(trim_repetition(&text), Some(expected));
}

#[test]
fn multibyte_repetition_is_trimmed_without_panicking() {
    let text = MULTIBYTE_PHRASE.repeat(PHRASE_REPEATS);
    assert_eq!(
        trim_repetition(&text),
        Some(MULTIBYTE_PHRASE.trim_end().to_string())
    );
}

#[test]
fn a_phrase_repeated_twice_in_long_text_is_kept() {
    let text = format!("{}{}", distinct_prose(), PHRASE.repeat(TWICE));
    assert_eq!(trim_repetition(&text), None);
}
