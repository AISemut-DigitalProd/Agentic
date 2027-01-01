use super::chart_spec::ChartSpec;
use super::text::{esc, fmt_num};

const MAX_TABLE_ROWS: usize = 400;
const CANDLE_HEADERS: [&str; 4] = ["Open", "High", "Low", "Close"];
const LABEL_HEADER: &str = "Label";
const MISSING: &str = "–";

fn header_cells(spec: &ChartSpec) -> Vec<String> {
    if !spec.candles.is_empty() && spec.series.is_empty() {
        return CANDLE_HEADERS.iter().map(|name| name.to_string()).collect();
    }
    spec.series
        .iter()
        .map(|series| {
            if series.name.is_empty() {
                spec.unit.clone()
            } else {
                series.name.clone()
            }
        })
        .collect()
}

fn row_cells(spec: &ChartSpec, row: usize) -> Vec<String> {
    if let Some([open, close, low, high]) = spec.candles.get(row).filter(|_| spec.series.is_empty())
    {
        return [open, high, low, close]
            .iter()
            .map(|value| fmt_num(**value))
            .collect();
    }
    spec.series
        .iter()
        .map(|series| {
            series
                .values
                .get(row)
                .copied()
                .flatten()
                .map_or_else(|| MISSING.to_string(), fmt_num)
        })
        .collect()
}

pub(super) fn chart_data_table(spec: &ChartSpec) -> String {
    let rows = spec.point_count().min(MAX_TABLE_ROWS);
    let mut html = String::from(
        r#"<details class="oui-chart-data"><summary>Data</summary><div class="oui-table-wrap"><table class="oui-table"><thead><tr>"#,
    );
    html.push_str(&format!("<th>{LABEL_HEADER}</th>"));
    for header in header_cells(spec) {
        html.push_str(&format!("<th>{}</th>", esc(&header)));
    }
    html.push_str("</tr></thead><tbody>");
    for row in 0..rows {
        let label = spec
            .labels
            .get(row)
            .cloned()
            .unwrap_or_else(|| format!("#{}", row + 1));
        html.push_str(&format!("<tr><td>{}</td>", esc(&label)));
        for cell in row_cells(spec, row) {
            html.push_str(&format!("<td>{cell}</td>"));
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table></div></details>");
    html
}
