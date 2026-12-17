const XML_DIRECTIVE: &str = "<?xml";
const DOCTYPE: &str = "<!doctype";
const COMMENT_OPEN: &str = "<!--";
const COMMENT_CLOSE: &str = "-->";
const METADATA_OPEN: &str = "<metadata";
const METADATA_CLOSE: &str = "</metadata>";
const TITLE_OPEN: &str = "<title";
const TITLE_CLOSE: &str = "</title>";
const SELF_CLOSING: &str = "/>";

pub fn strip_directives(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if lower[i..].starts_with(XML_DIRECTIVE)
            && let Some(end) = input[i..].find("?>")
        {
            i += end + 2;
            continue;
        }
        if lower[i..].starts_with(DOCTYPE)
            && let Some(end) = input[i..].find('>')
        {
            i += end + 1;
            continue;
        }
        i = push_char(&mut out, input, i);
    }
    out
}

pub fn strip_comments(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if let Some(close) = raw_text_close(&lower[i..]) {
            let end = lower[i..]
                .find(close)
                .map(|rel| i + rel + close.len())
                .unwrap_or(input.len());
            out.push_str(&input[i..end]);
            i = end;
            continue;
        }
        if lower[i..].starts_with(COMMENT_OPEN) {
            let Some(end) = input[i..].find(COMMENT_CLOSE) else {
                break;
            };
            i += end + COMMENT_CLOSE.len();
            continue;
        }
        i = push_char(&mut out, input, i);
    }
    out
}

pub fn strip_metadata(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let Some(rel) = lower[i..].find(METADATA_OPEN) else {
            out.push_str(&input[i..]);
            break;
        };
        let start = i + rel;
        out.push_str(&input[i..start]);
        let Some(gt_rel) = input[start..].find('>') else {
            out.push_str(&input[start..]);
            return out;
        };
        let tag_end = start + gt_rel + 1;
        if input[start..tag_end].trim_end().ends_with(SELF_CLOSING) {
            i = tag_end;
            continue;
        }
        i = match lower[tag_end..].find(METADATA_CLOSE) {
            Some(close_rel) => tag_end + close_rel + METADATA_CLOSE.len(),
            None => tag_end,
        };
    }
    out
}

pub fn strip_empty_titles(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let Some(rel) = lower[i..].find(TITLE_OPEN) else {
            out.push_str(&input[i..]);
            break;
        };
        let start = i + rel;
        let keep = start + TITLE_OPEN.len();
        let after = input[keep..].chars().next();
        if !after.is_none_or(|c| c == '>' || c == '/' || c.is_whitespace()) {
            out.push_str(&input[i..keep]);
            i = keep;
            continue;
        }
        out.push_str(&input[i..start]);
        let Some(gt_rel) = input[start..].find('>') else {
            out.push_str(&input[start..]);
            break;
        };
        let tag_end = start + gt_rel + 1;
        if input[start..tag_end].trim_end().ends_with(SELF_CLOSING) {
            i = tag_end;
            continue;
        }
        let Some(close_rel) = lower[tag_end..].find(TITLE_CLOSE) else {
            out.push_str(&input[start..]);
            break;
        };
        let close_end = tag_end + close_rel + TITLE_CLOSE.len();
        if !input[tag_end..tag_end + close_rel].trim().is_empty() {
            out.push_str(&input[start..close_end]);
        }
        i = close_end;
    }
    out
}

fn raw_text_close(lower_rest: &str) -> Option<&'static str> {
    if lower_rest.starts_with("<script") {
        Some("</script>")
    } else if lower_rest.starts_with("<style") {
        Some("</style>")
    } else {
        None
    }
}

fn push_char(out: &mut String, input: &str, i: usize) -> usize {
    let Some(ch) = input[i..].chars().next() else {
        return input.len();
    };
    out.push(ch);
    i + ch.len_utf8()
}
