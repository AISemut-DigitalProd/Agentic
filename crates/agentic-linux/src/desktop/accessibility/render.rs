use super::marks::Mark;

pub const MAX_RENDERED_MARKS: usize = 120;
pub const NO_MARKS: &str = "(no interactive elements found in the focused window)";
const NAME_CHARS: usize = 60;

pub fn render_marks(snapshot: u64, source: &str, marks: &[Mark]) -> String {
    let header = format!("WINDOW MARKS snapshot {snapshot} via {source}");
    if marks.is_empty() {
        return format!("{header}\n{NO_MARKS}");
    }
    let lines: Vec<String> = marks
        .iter()
        .take(MAX_RENDERED_MARKS)
        .map(render_mark)
        .collect();
    format!("{header}\n{}", lines.join("\n"))
}

pub fn render_mark(mark: &Mark) -> String {
    let (x, y) = mark.element.center();
    let name: String = mark.element.name.chars().take(NAME_CHARS).collect();
    format!(
        "{} [{}] \"{}\" ({x},{y})",
        mark.number, mark.element.role, name
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::accessibility::element::UiElement;

    fn mark(number: usize, name: &str) -> Mark {
        Mark {
            number,
            element: UiElement {
                role: "button".to_string(),
                name: name.to_string(),
                left: 800,
                top: 630,
                right: 824,
                bottom: 650,
            },
        }
    }

    #[test]
    fn renders_number_role_name_and_center() {
        assert_eq!(
            render_mark(&mark(14, "Simpan")),
            "14 [button] \"Simpan\" (812,640)"
        );
    }

    #[test]
    fn report_has_header_and_empty_notice() {
        let report = render_marks(3, "at-spi", &[mark(1, "OK")]);
        assert!(report.starts_with("WINDOW MARKS snapshot 3 via at-spi\n1 [button]"));
        assert!(render_marks(1, "ocr", &[]).ends_with(NO_MARKS));
    }

    #[test]
    fn long_names_are_truncated() {
        let long = "x".repeat(200);
        assert!(render_mark(&mark(1, &long)).len() < 100);
    }
}
