use super::snapshot::{Mark, MarkSnapshot};

const MARK_HEADER: &str = "Interactive marks (snapshot {id}); use click_mark, type_mark or hover_mark with the number and this snapshot id:";
const DISABLED_SUFFIX: &str = " [disabled]";
const MAX_LABEL_CHARS: usize = 60;
const ELLIPSIS: &str = "...";

pub fn format_mark_line(mark: &Mark) -> String {
    let disabled = if mark.disabled { DISABLED_SUFFIX } else { "" };
    format!(
        "{} [{}] \"{}\" ({},{}){}",
        mark.number,
        mark.role,
        shorten(&mark.label, MAX_LABEL_CHARS),
        mark.x,
        mark.y,
        disabled
    )
}

pub fn render_marks(snapshot: &MarkSnapshot) -> Option<String> {
    if snapshot.marks.is_empty() {
        return None;
    }
    let header = MARK_HEADER.replace("{id}", &snapshot.id.to_string());
    let lines: Vec<String> = snapshot.marks.iter().map(format_mark_line).collect();
    Some(format!("{header}\n{}", lines.join("\n")))
}

pub(crate) fn shorten(text: &str, max_chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max_chars {
        return flat;
    }
    let head: String = flat.chars().take(max_chars).collect();
    format!("{head}{ELLIPSIS}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(number: u32, role: &str, label: &str) -> Mark {
        Mark {
            number,
            role: role.into(),
            label: label.into(),
            x: 812,
            y: 640,
            disabled: false,
        }
    }

    #[test]
    fn formats_short_line() {
        let line = format_mark_line(&mark(14, "button", "Bayar sekarang"));
        assert_eq!(line, "14 [button] \"Bayar sekarang\" (812,640)");
    }

    #[test]
    fn marks_disabled_and_truncates() {
        let mut long = mark(1, "link", &"a".repeat(200));
        long.disabled = true;
        let line = format_mark_line(&long);
        assert!(line.contains("..."));
        assert!(line.ends_with("[disabled]"));
    }

    #[test]
    fn render_includes_snapshot_id() {
        let snapshot = MarkSnapshot {
            id: 3,
            marks: vec![mark(1, "button", "OK")],
        };
        let text = render_marks(&snapshot).unwrap();
        assert!(text.contains("snapshot 3"));
        assert!(text.contains("1 [button] \"OK\""));
    }

    #[test]
    fn render_empty_is_none() {
        assert!(render_marks(&MarkSnapshot::default()).is_none());
    }
}
