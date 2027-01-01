use serde_json::{Value, json};

use super::chart_data::{AREA, BAR, CANDLESTICK, DONUT, LINE, SCATTER};
use super::chart_spec::{ChartSeries, ChartSpec};

const ANIMATION_MS: u32 = 700;
const ZOOM_THRESHOLD: usize = 60;
const SYMBOL_THRESHOLD: usize = 30;
const BAR_LABEL_THRESHOLD: usize = 12;
const MARK_THRESHOLD: usize = 3;
const UP_COLOR: &str = "#22c55e";
const DOWN_COLOR: &str = "#ef4444";
const CANDLE_SERIES_NAME: &str = "OHLC";

pub(super) fn chart_option(spec: &ChartSpec) -> Value {
    if spec.kind == DONUT {
        return donut_option(spec);
    }
    let count = spec.point_count();
    let zoom = count > ZOOM_THRESHOLD;
    let legend = spec.series.len() > 1;
    let series: Vec<Value> = if spec.kind == CANDLESTICK {
        vec![candle_series(spec)]
    } else {
        spec.series
            .iter()
            .map(|series| axis_series(spec, series, count))
            .collect()
    };
    json!({
        "animationDuration": ANIMATION_MS,
        "grid": {"left": 8, "right": 18, "top": if legend { 56 } else { 40 },
                 "bottom": if zoom { 54 } else { 12 }, "containLabel": true},
        "tooltip": {"trigger": "axis", "confine": true,
                    "axisPointer": {"type": if spec.kind == CANDLESTICK { "cross" } else { "line" }}},
        "legend": {"show": legend, "top": 0, "icon": "roundRect", "itemWidth": 12, "itemHeight": 8},
        "xAxis": {"type": "category", "data": spec.labels,
                  "boundaryGap": matches!(spec.kind, BAR | CANDLESTICK),
                  "axisTick": {"show": false}, "axisLabel": {"hideOverlap": true}},
        "yAxis": {"type": "value", "scale": spec.kind != BAR,
                  "splitLine": {"lineStyle": {"type": "dashed"}}},
        "dataZoom": if zoom {
            json!([{"type": "inside"}, {"type": "slider", "height": 22, "bottom": 10}])
        } else {
            json!([])
        },
        "series": series,
    })
}

fn axis_series(spec: &ChartSpec, series: &ChartSeries, count: usize) -> Value {
    let single = spec.series.len() == 1;
    let mut entry = json!({
        "name": series.name,
        "data": series.values,
        "emphasis": {"focus": "series"},
    });
    match spec.kind {
        BAR => {
            entry["type"] = json!("bar");
            entry["barMaxWidth"] = json!(44);
            entry["itemStyle"] = json!({"borderRadius": [6, 6, 0, 0]});
            entry["label"] =
                json!({"show": single && count <= BAR_LABEL_THRESHOLD, "position": "top"});
        }
        SCATTER => {
            entry["type"] = json!("scatter");
            entry["symbolSize"] = json!(10);
        }
        _ => {
            entry["type"] = json!(LINE);
            entry["smooth"] = json!(0.25);
            entry["showSymbol"] = json!(count <= SYMBOL_THRESHOLD);
            entry["symbolSize"] = json!(7);
            entry["lineStyle"] = json!({"width": 2.5});
            if spec.kind == AREA || single {
                entry["areaStyle"] =
                    json!({"opacity": if spec.kind == AREA { 0.22 } else { 0.08 }});
            }
            if single && count >= MARK_THRESHOLD {
                entry["markPoint"] = json!({"symbolSize": 44,
                    "data": [{"type": "max", "name": "max"}, {"type": "min", "name": "min"}]});
            }
        }
    }
    entry
}

fn candle_series(spec: &ChartSpec) -> Value {
    let name = if spec.unit.is_empty() {
        CANDLE_SERIES_NAME
    } else {
        spec.unit.as_str()
    };
    json!({
        "type": CANDLESTICK,
        "name": name,
        "data": spec.candles,
        "itemStyle": {"color": UP_COLOR, "color0": DOWN_COLOR,
                      "borderColor": UP_COLOR, "borderColor0": DOWN_COLOR},
    })
}

fn donut_option(spec: &ChartSpec) -> Value {
    let values = spec
        .series
        .first()
        .map(|series| series.values.as_slice())
        .unwrap_or(&[]);
    let data: Vec<Value> = values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            value
                .filter(|number| *number > 0.0)
                .map(|number| (index, number))
        })
        .map(|(index, number)| {
            let label = spec
                .labels
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("#{}", index + 1));
            json!({"name": label, "value": number})
        })
        .collect();
    json!({
        "animationDuration": ANIMATION_MS,
        "tooltip": {"trigger": "item", "confine": true},
        "legend": {"type": "scroll", "orient": "vertical", "right": 0, "top": "middle",
                   "icon": "roundRect", "itemWidth": 12, "itemHeight": 8},
        "series": [{
            "type": "pie", "name": spec.unit, "radius": ["50%", "74%"], "center": ["36%", "50%"],
            "avoidLabelOverlap": true, "itemStyle": {"borderRadius": 6, "borderWidth": 2},
            "label": {"show": true, "formatter": "{d}%"},
            "data": data,
        }],
    })
}

pub(super) fn donut_has_data(spec: &ChartSpec) -> bool {
    spec.series
        .first()
        .is_some_and(|series| series.values.iter().flatten().any(|value| *value > 0.0))
}
