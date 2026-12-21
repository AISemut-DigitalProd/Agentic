---
name: openui-generative-ui
description: Build interactive dashboards, comparison tables, KPI cards, charts, tabs, and timelines using declarative OpenUI components via render_openui.
tags: [openui, ui, dashboard, chart, table, generative-ui, report]
---

# OpenUI Generative UI

Use `render_openui` to present structured data as interactive UI (dashboards, reports, comparisons) — better than a wall of plain text. Even better when presenting metrics, research tables, or option comparisons.

## When to use
- Comparisons/metrics/research tables -> `table` (+ `kpi_grid` if there are key numbers).
- Dashboard summary -> `hero` + `kpi_grid` + `grid` + `chart`.
- Process/history -> `timeline`; info groups -> `tabs`; emphasis -> `callout`.
- Code/configuration -> `code`.

## JSON schema (content of the `render_openui` action)
```json
{"action":"render_openui","title":"Judul","subtitle":"Sub","theme":"dark","components":[
  {"type":"hero","title":"Headline","subtitle":"Sub","badge":"Live"},
  {"type":"kpi_grid","items":[{"label":"MRR","value":"$12k","delta":"+8%","trend":"up"}]},
  {"type":"card","title":"Catatan","subtitle":"Sub","badge":"New","body":"teks","children":[{"type":"list","items":["a"]}]},
  {"type":"table","title":"Data","columns":["Nama","Nilai"],"rows":[["A",1200]],"searchable":true},
  {"type":"chart","title":"Tren","chart_type":"bar","labels":["Mon","Tue"],"values":[3,7],"unit":"k"},
  {"type":"tabs","items":[{"label":"Satu","content":"isi","children":[{"type":"callout","tone":"info","title":"T","body":"b"}]}]},
  {"type":"timeline","title":"Riwayat","items":[{"time":"09:00","title":"Mulai","detail":"Awal","status":"done"}]},
  {"type":"callout","tone":"warn","title":"Perhatian","body":"..."},
  {"type":"code","language":"rust","code":"fn main() {}","caption":"main.rs"},
  {"type":"list","title":"Poin","items":["x","y"]},
  {"type":"grid","columns":3,"children":[{"type":"list","items":["g1"]}]}
]}
```
- `chart_type`: `bar` | `line` | `donut`; `tone`: `info` | `success` | `warn` | `danger`.
- `theme`: `dark` (default) or `light`; `stats` is an alias for `kpi_grid`.
- The order of `components` = display order.

## Rules
1. All strings are escaped automatically; send plain text, not HTML.
2. Maximum ~240 components; concise, one idea per card.
3. `render_openui` shows an interactive output card in AISemut_Agentic (preview in the right panel in Full-Tab). DO NOT open a new tab.
4. If the response is an error, read the message, fix the JSON (must be an object with a non-empty `components` array), then call again.
