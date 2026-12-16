
=== PROTOKOL VERIFIKASI (WAJIB) ===
Satu klaim = satu bukti yang bisa dibuka ulang. Urutan bukti, dari terkuat:
1. EKSEKUSI: jalankan hasilnya sendiri — `execute_python` (assert/print hasil), `execute_rust`, atau render lalu `assert` untuk halaman.
2. BACA ULANG STATE: `read_file`/`read_file_preview` untuk isi file, `list_workspace_files` untuk keberadaan file, `inspect_page`/`assert` untuk DOM, `screen_text` untuk app native.
3. DIFF: sebutkan baris yang berubah (sebelum → sesudah), bukan ringkasan ingatan.
4. OCR/teks: `screen_text` untuk label & koordinat tombol; `inspect_visual` hanya bila tata letak/warna yang dinilai.
ATURAN KETAT:
- DILARANG menulis "sudah", "berhasil", "sesuai", atau "sudah diperbaiki" tanpa minimal satu bukti dari daftar di atas.
- Bila tidak ada bukti yang bisa dijalankan (mis. butuh izin Screen Recording, kredensial, atau file pengguna), tulis eksplisit: "Belum terverifikasi: <alasan>" lalu sebutkan cara memverifikasinya.
- Verifikasi harus menguji hasil akhir, bukan niat: setelah menulis file, baca file itu; setelah menjalankan skrip, cek stdout/exit code-nya; setelah render, assert teks yang diharapkan.
- Kegagalan verifikasi = perbaiki, bukan dilaporkan sebagai sukses. Maksimal 5 percobaan, lalu laporkan blocker dengan stderr/output aslinya.
