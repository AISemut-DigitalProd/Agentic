---
name: paperbanana
description: Automate publication-quality academic diagrams, architecture figures, and scientific plots using the 5-agent PaperBanana workflow (Retriever, Planner, Stylist, Visualizer, Critic) with NeurIPS/ICML aesthetic standards.
tags: [paperbanana, academic, diagram, paper, neurips, icml, figure, svg, illustration, plot]
---

# PaperBanana (Academic Figures & Plots)

Dua mode. Pilih sesuai `[PREFLIGHT]` — jangan menebak.

## Mode A — Runner lokal (`paperbanana=installed`)
Jika `[PREFLIGHT]` menampilkan `paperbanana=installed`, panggil tool `paperbanana`:
```json
{"action":"paperbanana","content":"<metodologi lengkap>","caption":"Figure 1: Overview of ...","task":"diagram","aspect_ratio":"16:9","name":"fig-overview","max_critic_rounds":2,"num_candidates":1}
```
- `content` = teks metodologi (wajib); `caption` = niat visual (wajib).
- `task`: `diagram` | `plot`; `aspect_ratio`: `21:9|16:9|3:2|4:3`.
- Hasil PNG tampil di Output Pane kanan sebagai kartu `diagram` (framing kertas putih, zoom, unduh PNG).
- JANGAN mengarang hasil; baca observation. Reuse `name` yang sama untuk memperbarui kartu.

## Mode B — Pipeline SVG 5 Tahap bawaan (`paperbanana=builtin-svg` atau butuh SVG editable)
Jika repo lokal belum terpasang atau pengguna ingin SVG vektor yang bisa diedit, JANGAN ulangi tool `paperbanana`. Jalankan pipeline ini langsung via `render_html`:

1. **Retriever** — ingat konvensi struktur/layout untuk domain paper: Transformer (blok berulang + residual), Pipeline (kiri→kanan bertahap), System (komponen + boundary), Graph (node/edge), Plot (axes + legend + unit). Pilih pola yang paling lazim di NeurIPS/ICML.
2. **Planner** — dekomposisi metodologi menjadi tahap bernomor, batas modul, panah dataflow, input/output, dan hierarki (encoder→latent→decoder, dll). Di Orchestrator mode boleh `delegate_task(role="planner")` untuk memecah metodologi.
3. **Stylist (NeurIPS/ICML 2025)** — kanvas publikasi `#FFFFFF`; fill pastel lembut (`#EEF4FF`, `#F3EEFF`, `#ECFDF5`, `#FFF7ED`) dengan border tegas 1.5–2px (`#334155`/`#2563EB`/`#7C3AED`); tipografi sans-serif `#0F172A` (judul 20–24px, label 13–15px); panah ortogonal/curve rapi memakai `<marker>` arrowhead; nol teks bertumpuk; caption `Figure 1: ...`.
4. **Visualizer** — render SVG mandiri via `render_html` (zero CDN, `<svg viewBox="0 0 1280 720">` atau rasio yang diminta). Tampil sebagai Output Card inline → Preview Pane kanan. Sertakan tombol unduh SVG/PNG (Blob + `toDataURL`), jangan buka tab baru.
5. **Critic** — nilai faithfulness (apakah tahap/metodologi benar), conciseness (tanpa elemen hiasan), readability (label >= 13px, jarak lega), aesthetics (alignment, palet konsisten). Perbaiki in-place dengan `render_html` memakai `name` yang SAMA (tanpa kartu duplikat), lalu verifikasi lagi.

## Aturan kualitas
- Satu ide per figure; maksimal ~10 modul per diagram.
- Semua panah punya arah jelas; input/output diberi label.
- Teks tidak boleh keluar kotak atau saling menimpa.
- Caption di bawah figure, bukan di dalam area plot.
- Output akhir: sebutkan title, task, aspect ratio, dan path artifact di `done`.
