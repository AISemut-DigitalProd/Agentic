# Canva Manual Slide Editing

Tujuan: mengedit/membuat desain Canva lewat UI, bukan fitur AI Canva.

## Alur
1. Buka desain; tunggu kanvas siap. Gunakan `inspect_visual` untuk koordinat.
2. Tambah teks dengan shortcut `t`, shape dengan `r`; klik kanvas dulu.
3. Ketik via `type` (ref contenteditable atau tanpa ref saat fokus).
4. Ganti teks: `Meta+a` lalu `type` dengan `clear:true`.
5. Posisikan dengan `drag`; cek tabrakan lewat `inspect_visual`.
6. Halaman baru: klik "Add page"; ulangi pola yang sama.
7. Ekspor hasil dengan `export_pdf`/`export_image` bila memungkinkan.

## Kualitas
- Margin aman 64px, judul 48-64px, body 20-24px.
- Maksimal 2 font dan 3 warna; alignment konsisten.
