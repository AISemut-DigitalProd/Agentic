---
name: openui-generative-ui
description: Build interactive dashboards, comparison tables, KPI cards, charts, tabs, and timelines using declarative OpenUI components via render_openui.
tags: [openui, ui, dashboard, chart, table, generative-ui, report]
---

# OpenUI Generative UI

Gunakan `render_openui` untuk menyajikan data terstruktur sebagai UI interaktif (dashboard, laporan, perbandingan) — lebih baik daripada dinding teks polos. Lebih baik lagi saat menyajikan metrik, tabel riset, atau perbandingan opsi.

## Kapan memakai
- Perbandingan/metrik/tabel riset -> `table` (+ `kpi_grid` bila ada angka kunci).
- Ringkasan dashboard -> `hero` + `kpi_grid` + `grid` + `chart`.
- Proses/riwayat -> `timeline`; kelompok info -> `tabs`; penekanan -> `callout`.
- Kode/konfigurasi -> `code`.

## Skema JSON (isi action `render_openui`)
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
- `theme`: `dark` (default) atau `light`; `stats` adalah alias `kpi_grid`.
- Urutan `components` = urutan tampil.

## Aturan
1. Semua string di-escape otomatis; kirim teks polos, bukan HTML.
2. Maksimal ~240 komponen; ringkas, satu ide per kartu.
3. `render_openui` menampilkan kartu output interaktif di AISemut_Agentic (preview di panel kanan saat Full-Tab). JANGAN membuka tab baru.
4. Jika respons error, baca pesan, perbaiki JSON (wajib object dengan array `components` tidak kosong), lalu panggil ulang.
