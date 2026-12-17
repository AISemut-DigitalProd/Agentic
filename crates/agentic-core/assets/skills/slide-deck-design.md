# Slide Deck Design (HTML/SVG)

Tujuan: membuat deck presentasi yang rapi, modern, dan siap diekspor PDF/PNG.

## Alur
1. Tentukan audiens, pesan utama, dan 3-6 slide. Satu slide = satu ide.
2. Gunakan `render_html` dengan HTML mandiri (tanpa aset eksternal): 16:9,
   `@page { size: 1280px 720px; margin: 0 }`, font system-ui.
3. Untuk deck besar (15–30 slide), kirim batch pertama dengan `render_html`
   (`name` tetap, `mode: "replace"`), lalu tambahkan slide berikutnya dengan
   `render_html` (`name` yang SAMA, `mode: "append"`). Jangan membuat kartu
   duplikat (`-v2`, `-part2`); semua slide tetap di 1 kartu output final yang
   diperbarui in-place. Pakai CSS `content-visibility: auto` per slide agar
   rendering tetap mulus; total HTML maksimal 2 MiB.
4. Setiap slide: judul tebal (44-64px), subjudul 20-24px, body 18-22px,
   padding 72-96px, maksimal 2 warna aksen.
5. Hierarki: angka besar untuk statistik, whitespace lega, grid 12 kolom.
6. Hindari gradien ramai, shadow berat, emoji berlebihan, dan teks < 16px.
7. Setelah render: `inspect_visual`, perbaiki tumpang tindih, lalu
   `export_pdf` dan `export_image`.

## Checklist kualitas
- Kontras teks >= 4.5:1; judul tidak terpotong.
- Tidak ada elemen keluar viewport; margin konsisten.
- Satu pesan per slide; bullet maksimal 5.
- Nomor slide dan nama deck konsisten di semua halaman.
