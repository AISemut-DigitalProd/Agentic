use super::element::UiElement;

const COLUMNS: usize = 7;
const SHOWING_FLAG: &str = "1";

pub fn parse_dump(dump: &str) -> Vec<UiElement> {
    dump.lines().filter_map(parse_row).collect()
}

fn parse_row(row: &str) -> Option<UiElement> {
    let cells: Vec<&str> = row.split('\t').collect();
    if cells.len() < COLUMNS || cells[6].trim() != SHOWING_FLAG {
        return None;
    }
    let value = |index: usize| cells[index].trim().parse::<i32>().ok();
    let (left, top, width, height) = (value(2)?, value(3)?, value(4)?, value(5)?);
    if width <= 0 || height <= 0 {
        return None;
    }
    Some(UiElement {
        role: cells[0].trim().to_string(),
        name: cells[1].trim().to_string(),
        left,
        top,
        right: left + width,
        bottom: top + height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_visible_rows_with_boxes() {
        let dump = "push button\tSimpan\t800\t630\t24\t20\t1";
        let elements = parse_dump(dump);
        assert_eq!(elements.len(), 1);
        assert_eq!(elements[0].role, "push button");
        assert_eq!(elements[0].center(), (812, 640));
    }

    #[test]
    fn skips_hidden_empty_and_malformed_rows() {
        let dump = "button\tA\t0\t0\t10\t10\t0\nbutton\tB\t0\t0\t0\t10\t1\nbroken\nbutton\tC\tx\t0\t10\t10\t1";
        assert!(parse_dump(dump).is_empty());
    }
}
