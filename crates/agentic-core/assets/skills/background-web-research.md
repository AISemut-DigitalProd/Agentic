# Background Web Research (Tanpa Mengganggu Tab Aktif)

Tujuan: riset informasi di latar belakang sehingga tab kerja pengguna tetap
utuh, fokus tetap di halaman yang sedang dilihat, dan fokus model hemat.

## Alur kerja (pilih sesuai jenis halaman)
1. `web_search` untuk penemuan: jalankan beberapa query berbeda, ambil 3-6
   URL terbaik. Hasil sudah berupa URL langsung (redirect DuckDuckGo dibuka),
   siap dipakai tanpa membuka tab.
2. `web_extract` untuk artikel, dokumentasi, README, JSON, atau halaman HTML
   statis — cepat, ringan, mengembalikan judul + teks + daftar tautan sitasi.
3. Riset latar belakang hanya mengambil dokumen teks publik dan tidak menjalankan JavaScript.

## Aturan
- JANGAN memakai `open_tab`/`navigate` untuk riset biasa; itu mengganggu tab
  pengguna. Gunakan `open_tab` HANYA jika pengguna minta melihat situs secara
  visual atau berinteraksi (klik/isi form) di halaman.
- Gunakan URL publik HTTP/S tanpa kredensial. Respons dibatasi 2 MiB.
- Jangan menyalin artikel utuh; parafrase + kutipan singkat.
