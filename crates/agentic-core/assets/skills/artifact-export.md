# Artifact Export

Tujuan: menghasilkan deliverable nyata dari pekerjaan browser.

## Aksi
- `render_html` {html, name}: simpan HTML mandiri dan tampilkan sebagai kartu output inline (preview di panel kanan).
- `export_pdf` {name}: PDF halaman aktif ke folder artifacts.
- `export_image` {name}: PNG viewport halaman aktif.
- `save_page_as`/`export_pdf` juga tersedia manual di menu File.

## Aturan
1. Sertakan CSS inline; jangan bergantung pada CDN.
2. Ukuran slide 1280x720 (16:9) atau 1080x1350 (portrait).
3. Setelah render, cek `inspect_visual`, lalu ekspor.
4. Laporkan path file hasil di ringkasan `done`.
