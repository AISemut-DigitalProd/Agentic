use std::collections::HashMap;

pub const MIN_REPETITION_CHARS: usize = 400;
pub const REPEAT_WINDOW_CHARS: usize = 60;
pub const MIN_REPEAT_COUNT: usize = 5;
pub const DOMINANCE_DIVISOR: usize = 2;

const SECOND_OCCURRENCE: usize = 2;

#[derive(Debug, Clone, Copy)]
struct WindowSeen {
    second_offset: Option<usize>,
    count: usize,
}

pub fn trim_repetition(text: &str) -> Option<String> {
    let offsets = char_offsets(text);
    let char_count = offsets.len() - 1;
    if char_count < MIN_REPETITION_CHARS {
        return None;
    }
    let cut = dominant_repeat_offset(text, &offsets, repeats_needed(char_count))?;
    let trimmed = text[..cut].trim_end();
    (trimmed.len() < text.len()).then(|| trimmed.to_string())
}

fn repeats_needed(char_count: usize) -> usize {
    MIN_REPEAT_COUNT.max(char_count.div_ceil(REPEAT_WINDOW_CHARS * DOMINANCE_DIVISOR))
}

fn char_offsets(text: &str) -> Vec<usize> {
    text.char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(text.len()))
        .collect()
}

fn dominant_repeat_offset(text: &str, offsets: &[usize], needed: usize) -> Option<usize> {
    let mut seen: HashMap<&str, WindowSeen> = HashMap::new();
    for start in 0..offsets.len() - REPEAT_WINDOW_CHARS {
        let begin = offsets[start];
        let window = &text[begin..offsets[start + REPEAT_WINDOW_CHARS]];
        let entry = seen.entry(window).or_insert(WindowSeen {
            second_offset: None,
            count: 0,
        });
        entry.count += 1;
        if entry.count == SECOND_OCCURRENCE {
            entry.second_offset = Some(begin);
        }
        if entry.count >= needed {
            return entry.second_offset;
        }
    }
    None
}
