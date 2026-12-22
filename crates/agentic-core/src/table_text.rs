const COLUMN_SEPARATOR: &str = " | ";
const HEADER_RULE_CHAR: char = '-';
const RULE_JUNCTION: &str = "-+-";

fn column_widths(grid: &[Vec<String>]) -> Vec<usize> {
    let columns = grid.iter().map(Vec::len).max().unwrap_or(0);
    (0..columns)
        .map(|column| {
            grid.iter()
                .filter_map(|row| row.get(column))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect()
}

fn render_row(row: &[String], widths: &[usize]) -> String {
    let cells: Vec<String> = widths
        .iter()
        .enumerate()
        .map(|(column, width)| {
            let cell = row.get(column).map_or("", String::as_str);
            format!("{cell:<width$}")
        })
        .collect();
    cells.join(COLUMN_SEPARATOR).trim_end().to_string()
}

fn header_rule(widths: &[usize]) -> String {
    let rules: Vec<String> = widths
        .iter()
        .map(|width| HEADER_RULE_CHAR.to_string().repeat(*width))
        .collect();
    rules.join(RULE_JUNCTION)
}

pub fn table_to_text(grid: &[Vec<String>]) -> String {
    let widths = column_widths(grid);
    let mut lines: Vec<String> = grid.iter().map(|row| render_row(row, &widths)).collect();
    if lines.len() > 1 {
        lines.insert(1, header_rule(&widths));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::table_to_text;

    fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect()
    }

    #[test]
    fn aligns_columns_and_rules_the_header() {
        let table = grid(&[
            &["Item", "Harga"],
            &["Kopi", "15000"],
            &["Teh manis", "9000"],
        ]);
        let expected = "Item      | Harga\n----------+------\nKopi      | 15000\nTeh manis | 9000";
        assert_eq!(table_to_text(&table), expected);
    }

    #[test]
    fn pads_ragged_rows() {
        let table = grid(&[&["a", "b", "c"], &["1"]]);
        assert_eq!(table_to_text(&table), "a | b | c\n--+---+--\n1 |   |");
    }

    #[test]
    fn counts_characters_not_bytes() {
        let table = grid(&[&["Kota", "N"], &["Zürich", "1"]]);
        let text = table_to_text(&table);
        assert!(text.contains("Zürich | 1"));
        assert!(text.contains("Kota   | N"));
    }

    #[test]
    fn single_row_has_no_rule_and_empty_grid_is_empty() {
        assert_eq!(table_to_text(&grid(&[&["x", "y"]])), "x | y");
        assert_eq!(table_to_text(&[]), "");
    }
}
