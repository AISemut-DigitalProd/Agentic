use serde_json::Value;

const OPEN_BRACE: char = '{';
const CLOSE_BRACE: char = '}';
const QUOTE: char = '"';
const ESCAPE: char = '\\';

pub fn extract_json(text: &str) -> Option<Value> {
    text.match_indices(OPEN_BRACE)
        .find_map(|(start, _)| balanced_object(&text[start..]))
}

fn balanced_object(candidate: &str) -> Option<Value> {
    let end = balanced_end(candidate)?;
    serde_json::from_str(&candidate[..end]).ok()
}

fn balanced_end(candidate: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, ch) in candidate.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == ESCAPE {
                escaped = true;
            } else if ch == QUOTE {
                in_string = false;
            }
            continue;
        }
        match ch {
            QUOTE => in_string = true,
            OPEN_BRACE => depth += 1,
            CLOSE_BRACE => {
                depth -= 1;
                if depth == 0 {
                    return Some(offset + ch.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}
