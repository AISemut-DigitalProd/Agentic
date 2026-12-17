# Form Automation

Tujuan: mengisi form multi-langkah dengan aman dan terverifikasi.

## Alur
1. Baca konteks elemen (ref, label, type). Petakan data ke field dengan label.
2. Isi satu field per aksi `type` dengan `clear:true`; gunakan `select` untuk
   dropdown, `check` untuk checkbox/radio.
3. Untuk form panjang gunakan `batch` (maks 10 langkah) lalu `wait_for`.
4. Baca ulang nilai via `eval_js`/konteks untuk memastikan benar.
5. JANGAN klik tombol submit/booking/pay sebelum pengguna meminta eksplisit.
6. Jika ada CAPTCHA/login, gunakan `ask_user`.

## Verifikasi
- Semua field wajib terisi; tidak ada error validasi terlihat.
- Tampilkan ringkasan nilai sebelum submit.
