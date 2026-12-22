const MIN_TOKEN_CHARS: usize = 3;
const STOP_WORDS: &[&str] = &[
    "the", "and", "for", "with", "that", "this", "you", "are", "was", "have", "from", "yang",
    "dan", "untuk", "dengan", "dari", "ini", "itu", "saya", "aku", "kamu", "anda", "bisa",
    "tolong", "buat", "buatkan", "mohon", "agar", "atau", "pada", "dalam", "ke", "di", "nya",
    "tidak", "bukan", "jadi", "sudah", "belum", "lebih", "tapi", "lalu",
];
const CONTINUATION_CUES: &[&str] = &[
    "lanjut",
    "lanjutkan",
    "sebelumnya",
    "tadi",
    "terakhir",
    "perbaiki",
    "revisi",
    "tambahkan",
    "tambah",
    "ubah",
    "ganti",
    "edit",
    "ulang",
    "lanjutan",
    "tersebut",
    "disini",
    "sini",
    "situ",
    "juga",
    "dong",
    "continue",
    "previous",
    "earlier",
    "last",
    "fix",
    "revise",
    "add",
    "change",
    "update",
    "again",
    "same",
    "more",
    "shorter",
    "longer",
    "translate",
    "next",
    "here",
    "there",
];
const ID_SUFFIXES: &[&str] = &["nya", "lah", "pun", "ku", "mu"];
const MIN_STEM_CHARS: usize = 3;
const POSSESSIVE_SUFFIX: &str = "nya";
const MIN_POSSESSIVE_CHARS: usize = 5;

pub fn topic_related(previous_prompt: &str, next_prompt: &str) -> bool {
    if words(next_prompt).any(|word| is_continuation(&word)) {
        return true;
    }
    let previous = keywords(previous_prompt);
    let next = keywords(next_prompt);
    if previous.is_empty() || next.is_empty() {
        return true;
    }
    next.iter().any(|word| previous.contains(word))
}

fn is_continuation(word: &str) -> bool {
    CONTINUATION_CUES.contains(&word)
        || (word.ends_with(POSSESSIVE_SUFFIX) && word.chars().count() >= MIN_POSSESSIVE_CHARS)
}

fn strip_id_suffix(word: String) -> String {
    ID_SUFFIXES
        .iter()
        .find_map(|suffix| {
            word.strip_suffix(suffix)
                .filter(|stem| stem.chars().count() >= MIN_STEM_CHARS)
        })
        .map_or_else(|| word.clone(), str::to_string)
}

fn words(text: &str) -> impl Iterator<Item = String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_string)
        .collect::<Vec<_>>()
        .into_iter()
}

fn keywords(text: &str) -> Vec<String> {
    words(text)
        .map(strip_id_suffix)
        .filter(|word| word.chars().count() >= MIN_TOKEN_CHARS)
        .filter(|word| !STOP_WORDS.contains(&word.as_str()))
        .collect()
}
