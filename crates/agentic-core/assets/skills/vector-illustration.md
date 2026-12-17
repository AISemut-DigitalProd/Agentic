# Vector Illustration (SVG)

Tujuan: membuat/mengedit ilustrasi vektor presisi.

## Alur
1. `render_html` dengan `<svg viewBox="0 0 1280 720">`; semua bentuk inline.
2. Gunakan `<path d="M... C...">` untuk kurva Bezier; `<g>` + `transform` untuk grup.
3. Untuk pen tool programatik, buat helper JS `window.vec.addPath(points, style)` yang
   menghasilkan `d` dari cubic segments; ekspos update node via `eval_js`.
4. Konsisten: grid 8px, stroke 2-6px, fill/outline dari palet yang sama.
5. Verifikasi `inspect_visual`; ekspor `export_image` (PNG) atau simpan `.svg` via
   filesystem MCP / download link di halaman.

## Kualitas
- Hindari path self-intersect yang tidak disengaja; tutup shape dengan `Z`.
- Gunakan id unik dan grup bernama agar mudah diedit ulang.
