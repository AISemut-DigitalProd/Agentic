const PRESERVED_TAGS: [&str; 5] = ["text", "tspan", "textpath", "style", "script"];

pub fn collapse_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut preserve = 0usize;
    while i < input.len() {
        if input.as_bytes()[i] == b'<' {
            let Some(gt_rel) = input[i..].find('>') else {
                out.push_str(&input[i..]);
                break;
            };
            let end = i + gt_rel + 1;
            let tag = &input[i..end];
            if PRESERVED_TAGS.contains(&tag_name_lower(tag).as_str()) {
                if tag.starts_with("</") {
                    preserve = preserve.saturating_sub(1);
                } else if !tag.trim_end().ends_with("/>") {
                    preserve += 1;
                }
            }
            out.push_str(tag);
            i = end;
            continue;
        }
        let next = input[i..].find('<').map_or(input.len(), |rel| i + rel);
        let text = &input[i..next];
        let droppable = preserve == 0 && text.trim().is_empty() && out.ends_with('>');
        if !droppable {
            out.push_str(text);
        }
        i = next;
    }
    out
}

fn tag_name_lower(tag: &str) -> String {
    tag.trim_start_matches('<')
        .trim_start_matches('/')
        .chars()
        .take_while(|ch| !ch.is_whitespace() && *ch != '/' && *ch != '>')
        .collect::<String>()
        .to_ascii_lowercase()
}
