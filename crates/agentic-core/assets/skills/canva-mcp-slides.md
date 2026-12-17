# Canva Slides via MCP

IMPORTANT: `generate-design`/`create-design` consume Canva AI credits. If you see `credit_quota_exceeded`, stop and switch to skill `canva-credit-safe-slides` (search-designs -> copy-design -> edit-design). Never retry AI generation.

Tujuan: membuat deck Canva native (editable) lewat Canva MCP.

## Urutan
1. `list_mcp` lalu `mcp_tools server="canva"`. Jika belum authorized, jalankan
   alur OAuth (browser) dan minta pengguna menyetujui sekali.
2. `create-design` / `generate-design` dengan brief lengkap: jumlah slide,
   ukuran 1920x1080, warna, font, outline per slide. Untuk template brand gunakan
   `search-brand-templates` + `create-design-from-brand-template` (Pro/Enterprise).
3. Design generation async: simpan job id, poll sampai success, lalu buka
   `edit_url` di Canva untuk inspeksi.
4. `read-design` untuk memeriksa isi/ geometri; `edit-design` untuk perubahan
   batch kecil (<=180 operasi), commit transaction setelah selesai.
5. `export-design` format pdf/png/pptx; verifikasi file dan tautkan ke pengguna.

## Fallback
Jika MCP belum terhubung, gunakan skill `canva-slide-edit` (UI manual) atau
`render_html` + `export_pdf` untuk deck lokal, lalu unggah ke Canva.

## Kualitas
- Satu pesan per slide; teks >=24px body, judul 48-70px.
- Maks 2 font, 3 warna, margin 64-96px, kontras tinggi.
- Jangan auto-commit transaksi edit yang belum diverifikasi.
