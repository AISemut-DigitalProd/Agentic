# SVG & Canvas Drawing

Tujuan: menggambar diagram/ilustrasi tajam langsung di halaman.

## Aturan
1. Pakai `render_html` dengan `<svg viewBox="0 0 1280 720">` untuk diagram.
2. Definisikan palet 3-5 warna; konsisten untuk fill, stroke, teks.
3. Gunakan grid dan alignment: kotak 160x80, gap 32, sudut 12-16px.
4. Panah memakai marker `<marker>`; label di tengah garis, font >= 16px.
5. Untuk canvas interaktif gunakan `eval_js` + `getContext('2d')`, simpan
   state di variabel global agar bisa diubah pada langkah berikutnya.
6. Verifikasi dengan `inspect_visual`; ekspor `export_image`/`export_pdf`.

## Larangan
- Jangan memuat gambar/font dari URL yang tidak pasti tersedia.
- Jangan menumpuk teks di atas shape tanpa kontras yang cukup.
