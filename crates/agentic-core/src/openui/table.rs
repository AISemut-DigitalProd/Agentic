use serde_json::{Map, Value};

use super::text::{array, cell_text, esc, text_field};

pub(super) fn render_table(obj: &Map<String, Value>, idx: usize) -> String {
    let title = text_field(obj.get("title"));
    let searchable = obj
        .get("searchable")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let table_id = format!("oui-table-{idx}");
    let columns = array(obj, "columns");
    let rows = array(obj, "rows");
    let column_count = columns.len().max(
        rows.iter()
            .filter_map(Value::as_array)
            .map(Vec::len)
            .max()
            .unwrap_or(0),
    );
    let mut html = String::from(r#"<section class="oui-card">"#);
    if !title.is_empty() {
        html.push_str(&format!("<h3>{}</h3>", esc(&title)));
    }
    if searchable {
        html.push_str(&format!(
            r#"<input class="oui-search" type="search" placeholder="Filter rows..." aria-label="Filter rows" data-oui-search="{table_id}">"#
        ));
    }
    html.push_str(&format!(
        r#"<div class="oui-table-wrap"><table class="oui-table" id="{table_id}" data-oui-table><thead><tr>"#
    ));
    for (i, column) in columns.iter().enumerate() {
        html.push_str(&format!(
            r#"<th scope="col" tabindex="0" data-col="{i}">{}<span class="oui-sort" aria-hidden="true"></span></th>"#,
            esc(&text_field(Some(column)))
        ));
    }
    html.push_str("</tr></thead><tbody>");
    if rows.is_empty() {
        if column_count > 0 {
            html.push_str(&format!(
                r#"<tr><td colspan="{column_count}" class="oui-empty">No rows.</td></tr>"#
            ));
        }
    } else {
        for row in rows {
            let cells = row.as_array().map(Vec::as_slice).unwrap_or(&[]);
            html.push_str("<tr>");
            for cell in cells {
                html.push_str(&format!("<td>{}</td>", esc(&cell_text(cell))));
            }
            html.push_str("</tr>");
        }
    }
    html.push_str("</tbody></table></div></section>");
    html
}
