const EDITOR_ATTRS: [&str; 5] = [
    "xmlns:inkscape",
    "xmlns:sodipodi",
    "inkscape:",
    "sodipodi:",
    "data-name",
];

pub fn strip_editor_attrs(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let Some(rel) = input[i..].find('<') else {
            out.push_str(&input[i..]);
            break;
        };
        let start = i + rel;
        out.push_str(&input[i..start]);
        let Some(gt_rel) = input[start..].find('>') else {
            out.push_str(&input[start..]);
            break;
        };
        let end = start + gt_rel + 1;
        let tag = EDITOR_ATTRS
            .iter()
            .fold(input[start..end].to_string(), |tag, attr| {
                remove_attr(&tag, attr)
            });
        out.push_str(&tag);
        i = end;
    }
    out
}

fn remove_attr(tag: &str, name: &str) -> String {
    let bytes = tag.as_bytes();
    let mut out = String::with_capacity(tag.len());
    let mut i = 0;
    while let Some(rel) = tag[i..].find(name) {
        let start = i + rel;
        let keep = start + name.len();
        let boundary = start == 0 || bytes[start - 1].is_ascii_whitespace();
        let value_start = boundary.then(|| attr_value_start(bytes, keep)).flatten();
        let Some(value_start) = value_start else {
            out.push_str(&tag[i..keep]);
            i = keep;
            continue;
        };
        out.push_str(&tag[i..start]);
        while out.ends_with([' ', '\n', '\t']) {
            out.pop();
        }
        i = attr_value_end(bytes, value_start);
    }
    out.push_str(&tag[i..]);
    out
}

fn attr_value_start(bytes: &[u8], from: usize) -> Option<usize> {
    let mut j = from;
    while j < bytes.len() && !ends_name(bytes[j]) && bytes[j] != b'=' {
        j += 1;
    }
    j = skip_space(bytes, j);
    if bytes.get(j) != Some(&b'=') {
        return None;
    }
    Some(skip_space(bytes, j + 1))
}

fn attr_value_end(bytes: &[u8], from: usize) -> usize {
    let mut j = from;
    if let Some(&quote) = bytes.get(j).filter(|b| **b == b'"' || **b == b'\'') {
        j += 1;
        while j < bytes.len() && bytes[j] != quote {
            j += 1;
        }
        return (j + 1).min(bytes.len());
    }
    while j < bytes.len() && !ends_name(bytes[j]) {
        j += 1;
    }
    j
}

fn ends_name(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == b'>' || byte == b'/'
}

fn skip_space(bytes: &[u8], mut j: usize) -> usize {
    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
        j += 1;
    }
    j
}
