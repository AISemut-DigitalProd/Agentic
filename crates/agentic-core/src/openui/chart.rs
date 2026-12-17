use serde_json::{Map, Value};

use super::chart_data::{chart_data, chart_kind};
use super::text::{esc, fmt_num, short_label, text_field};

const PALETTE: [&str; 6] = [
    "#38bdf8", "#818cf8", "#34d399", "#fbbf24", "#f472b6", "#60a5fa",
];

pub(super) fn render_chart(obj: &Map<String, Value>, idx: usize, default_kind: &str) -> String {
    let title = text_field(obj.get("title"));
    let (labels, values, unit) = chart_data(obj);
    let kind = chart_kind(obj, default_kind);
    let n = values.len();
    let mut html = String::from(r#"<section class="oui-card oui-chart">"#);
    if !title.is_empty() || !unit.is_empty() {
        html.push_str(r#"<div class="oui-row">"#);
        if !title.is_empty() {
            html.push_str(&format!("<h3>{}</h3>", esc(&title)));
        }
        if !unit.is_empty() {
            html.push_str(&format!(r#"<span class="oui-unit">{}</span>"#, esc(&unit)));
        }
        html.push_str("</div>");
    }
    if n == 0 {
        html.push_str(r#"<div class="oui-empty">No chart data.</div></section>"#);
        return html;
    }
    let unit_txt = if unit.is_empty() {
        String::new()
    } else {
        format!(" {}", esc(&unit))
    };
    let label_at = |i: usize| -> String {
        labels
            .get(i)
            .filter(|label| !label.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("#{}", i + 1))
    };
    match kind {
        "line" => {
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for value in &values {
                lo = lo.min(*value);
                hi = hi.max(*value);
            }
            let lo = lo.min(0.0);
            let span = (hi - lo).max(1e-9);
            let x_at = |i: usize| -> f64 {
                if n == 1 {
                    360.0
                } else {
                    24.0 + 672.0 * i as f64 / (n - 1) as f64
                }
            };
            let y_at = |value: f64| -> f64 { 210.0 - (value - lo) / span * 176.0 };
            let points: Vec<String> = values
                .iter()
                .enumerate()
                .map(|(i, value)| format!("{:.1},{:.1}", x_at(i), y_at(*value)))
                .collect();
            let mut svg = format!(
                r##"<svg class="oui-svg" viewBox="0 0 720 280" role="img" aria-label="{label}"><defs><linearGradient id="oui-line-{idx}" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#38bdf8"/><stop offset="1" stop-color="#818cf8"/></linearGradient></defs><line x1="24" y1="210.5" x2="696" y2="210.5" stroke="currentColor" stroke-opacity=".12"/><polyline fill="none" stroke="url(#oui-line-{idx})" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" points="{points}"/>"##,
                label = esc(&title),
                points = points.join(" "),
            );
            let stride = n.div_ceil(8);
            for (i, value) in values.iter().enumerate() {
                let (x, y) = (x_at(i), y_at(*value));
                let label = label_at(i);
                svg.push_str(&format!(
                    r##"<circle cx="{x:.1}" cy="{y:.1}" r="4" fill="#38bdf8"><title>{label}: {value}{unit}</title></circle>"##,
                    value = fmt_num(*value),
                    unit = unit_txt,
                    label = esc(&label),
                ));
                if n <= 12 || i % stride == 0 {
                    svg.push_str(&format!(
                        r#"<text class="oui-axis" x="{x:.1}" y="234" text-anchor="middle">{label}</text>"#,
                        label = esc(&short_label(&label, 12)),
                    ));
                }
            }
            svg.push_str("</svg>");
            html.push_str(&svg);
        }
        "donut" => {
            let total: f64 = values.iter().map(|value| value.max(0.0)).sum();
            if total <= 0.0 {
                html.push_str(
                    r#"<div class="oui-empty">No positive values to chart.</div></section>"#,
                );
                return html;
            }
            let radius = 72.0;
            let circumference = 2.0 * std::f64::consts::PI * radius;
            let mut slices = String::new();
            let mut legend = String::from(r#"<ul class="oui-legend">"#);
            let mut offset = 0.0;
            for (i, value) in values.iter().enumerate() {
                let value = value.max(0.0);
                let arc = circumference * value / total;
                let dash_offset = -offset;
                let color = PALETTE[i % PALETTE.len()];
                let label = label_at(i);
                let percent = value / total * 100.0;
                slices.push_str(&format!(
                    r#"<circle cx="110" cy="110" r="{radius}" fill="none" stroke="{color}" stroke-width="26" stroke-dasharray="{arc:.2} {rest:.2}" stroke-dashoffset="{dash_offset:.2}" transform="rotate(-90 110 110)"><title>{label}: {value}{unit} ({percent}%)</title></circle>"#,
                    radius = radius,
                    color = color,
                    arc = arc,
                    rest = circumference - arc,
                    dash_offset = dash_offset,
                    label = esc(&label),
                    value = fmt_num(value),
                    unit = unit_txt,
                    percent = fmt_num(percent),
                ));
                legend.push_str(&format!(
                    r#"<li><span class="oui-swatch" style="background:{color}"></span><span class="oui-legend-label">{label}</span><span class="oui-legend-val">{value}{unit}</span></li>"#,
                    color = color,
                    label = esc(&label),
                    value = fmt_num(value),
                    unit = unit_txt,
                ));
                offset += arc;
            }
            legend.push_str("</ul>");
            let center_caption = esc(if unit.is_empty() { "total" } else { &unit });
            html.push_str(&format!(
                r#"<div class="oui-donut"><svg class="oui-svg oui-donut-svg" viewBox="0 0 220 220" role="img" aria-label="{label}">{slices}<text class="oui-donut-total" x="110" y="109">{total}</text><text class="oui-donut-cap" x="110" y="128">{caption}</text></svg>{legend}</div>"#,
                label = esc(&title),
                slices = slices,
                total = fmt_num(total),
                caption = center_caption,
                legend = legend,
            ));
        }
        _ => {
            let max = values.iter().cloned().fold(0.0_f64, f64::max);
            let scale_max = if max <= 0.0 { 1.0 } else { max };
            let slot = 688.0 / n as f64;
            let bar_width = (slot * 0.62).min(64.0);
            let mut svg = format!(
                r##"<svg class="oui-svg" viewBox="0 0 720 280" role="img" aria-label="{label}"><defs><linearGradient id="oui-bar-{idx}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#38bdf8"/><stop offset="1" stop-color="#818cf8"/></linearGradient></defs><line x1="16" y1="210.5" x2="704" y2="210.5" stroke="currentColor" stroke-opacity=".12"/>"##,
                label = esc(&title),
            );
            for (i, value) in values.iter().enumerate() {
                let height = (value.max(0.0) / scale_max * 180.0).max(2.0);
                let x = 16.0 + slot * i as f64 + (slot - bar_width) / 2.0;
                let y = 210.0 - height;
                let center = 16.0 + slot * i as f64 + slot / 2.0;
                let label = label_at(i);
                svg.push_str(&format!(
                    r#"<rect x="{x:.1}" y="{y:.1}" width="{width:.1}" height="{height:.1}" rx="6" fill="url(#oui-bar-{idx})"><title>{label}: {value}{unit}</title></rect><text class="oui-axis" x="{center:.1}" y="234" text-anchor="middle">{axis}</text>"#,
                    x = x,
                    y = y,
                    width = bar_width,
                    height = height,
                    label = esc(&label),
                    value = fmt_num(*value),
                    unit = unit_txt,
                    center = center,
                    axis = esc(&short_label(&label, 12)),
                ));
            }
            svg.push_str("</svg>");
            html.push_str(&svg);
        }
    }
    html.push_str("</section>");
    html
}
