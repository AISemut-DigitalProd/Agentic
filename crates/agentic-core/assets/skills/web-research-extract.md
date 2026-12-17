# Web Research & Extraction

Tujuan: mengumpulkan fakta dari web dan menyajikannya dengan sumber.

## Alur
1. `open_tab` untuk sumber; jangan menimpa tab kerja pengguna.
2. Ekstrak dengan `eval_js` (`document.querySelectorAll`, `innerText`),
   batasi output agar tidak membanjiri konteks.
3. Catat URL + kutipan pendek untuk setiap klaim. Minimal 2 sumber independen.
4. Bedakan fakta, opini, dan angka yang perlu diverifikasi.
5. Rangkum dalam tabel/daftar; tautkan URL sumber di akhir.
6. Jangan menyalin artikel utuh; parafrase + kutipan singkat.
