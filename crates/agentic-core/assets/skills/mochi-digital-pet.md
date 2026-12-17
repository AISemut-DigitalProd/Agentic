---
name: mochi-digital-pet
description: Mengintegrasikan Mochi sebagai virtual pet interaktif di aplikasi browser dengan animasi Lottie transparan, emosi, perawatan, progres, dan pengingat opsional.
---

# Mochi Digital Pet

## Tujuan

Implementasikan digital companion orisinal berbentuk monster kecil chubby, lucu, minimalis, dengan tampilan semi-3D. Pet hadir sebagai widget mengambang yang tidak mengganggu aktivitas pengguna. Gunakan aset Mochi yang disediakan, bukan gambar eksternal acak.

## Instruksi integrasi

1. Periksa struktur proyek, framework, sistem build, dan dependensi yang sudah tersedia sebelum mengubah kode.
2. Gunakan komponen UI dan penyimpanan yang sesuai dengan arsitektur aplikasi. Jika proyek berupa ekstensi Chrome/Chromium, gunakan Manifest V3, content script atau panel ekstensi sesuai kebutuhan, dan `chrome.storage.local`. Untuk aplikasi web biasa gunakan LocalStorage atau IndexedDB.
3. Ekstrak paket `Mochi_Digital_Pet_Lottie.zip` ke direktori aset proyek. Temukan file JSON atau dotLottie berdasarkan nama ekspresi di bawah; jangan mengasumsikan struktur ZIP tanpa memeriksanya.
4. Gunakan player Lottie yang kompatibel. Utamakan JSON vektor melalui `lottie-web` atau gunakan player dotLottie untuk file `.lottie`. Bundel dependensi secara lokal untuk ekstensi; jangan menjalankan kode CDN jarak jauh.
5. Buat satu komponen pet yang dapat digunakan ulang, satu pengelola state, dan satu pengelola animasi. Jangan menimpa fitur aplikasi yang sudah ada.
6. Jalankan build dan pengujian yang tersedia; laporkan hasil aktual, perubahan file, dan keterbatasan.

## Desain widget

- Posisi awal kanan bawah, dengan ukuran karakter sekitar 112–160 px dan latar karakter transparan.
- Karakter dapat digeser, diperkecil, disembunyikan, dan ditampilkan kembali.
- Klik karakter membuka panel kecil untuk status dan tindakan; klik di luar menutup panel.
- Gunakan nama Mochi sebagai nama default, dapat diubah pengguna.
- Jangan mengambil fokus keyboard tanpa interaksi pengguna. Tombol harus memiliki label aksesibel. Hormati `prefers-reduced-motion`.
- Untuk ekstensi, isolasi CSS dengan Shadow DOM bila memungkinkan. Jangan mengganggu input, tombol, atau layout halaman host.

## Aset animasi

| State | Nama dasar aset | Perilaku |
|---|---|---|
| idle | idle | Bernapas dan berkedip lembut |
| smile | smile | Tersenyum saat diberi makan |
| laugh | laugh | Tertawa saat bermain |
| wink | wink | Kedipan setelah interaksi ringan |
| surprised | surprised | Terkejut saat ada hadiah |
| love | love | Senang saat dielus |
| angry | angry | Kesal saat kebutuhan rendah |
| sad | sad | Sedih saat kebahagiaan rendah |
| sleep | sleep | Tidur dan memulihkan energi |
| tired | tired | Mengantuk saat energi rendah |
| nervous | nervous | Gugup saat kebutuhan mulai rendah |
| jump | jump | Melompat saat naik level |

Gunakan latar transparan, rasio 1:1, dan resolusi sumber 512 × 512 jika tersedia. Animasi idle dan sleep dapat berulang; ekspresi aksi diputar sekali lalu kembali ke mood dasar. Jangan memuat ulang player setiap perubahan kecil. Jika aset tidak tersedia atau gagal dimuat, gunakan fallback lokal yang jelas dan jangan mengklaim aset berhasil diputar.

## Model data

```json
{
  "version": 1,
  "name": "Mochi",
  "satiety": 65,
  "energy": 80,
  "happiness": 75,
  "bond": 40,
  "xp": 25,
  "level": 1,
  "coins": 0,
  "sleeping": false,
  "lastUpdatedAt": null,
  "lastDailyRewardDate": null,
  "position": null,
  "hidden": false,
  "settings": {"reminders": false, "sound": false, "reducedMotion": false}
}
```

`lastUpdatedAt` diisi timestamp aktual saat inisialisasi. Semua statistik kebutuhan dibatasi 0–100. EXP setiap level 100; simpan sisa EXP saat naik level. Koin tidak negatif. Simpan state setelah perubahan dan pulihkan saat aplikasi dibuka kembali. Validasi data tersimpan dan lakukan migrasi versi jika diperlukan.

## Skill aktif

| ID | Aksi | Kenyang | Energi | Bahagia | Bond | EXP | Animasi |
|---|---|---:|---:|---:|---:|---:|---:|
| feed | Makan | +20 | +5 | +5 | +3 | +5 | smile |
| play | Bermain | -10 | -15 | +25 | +10 | +15 | laugh |
| sleep | Tidur | 0 | pulih seiring waktu | 0 | 0 | 0 | sleep |
| pet | Elus | 0 | 0 | +10 | +15 | +5 | love |
| train | Latihan | -10 | -10 | +5 | +5 | +30 | jump |
| wake | Bangunkan | 0 | 0 | 0 | 0 | 0 | idle |

- Bermain memerlukan energi minimal 15 dan kenyang minimal 10. Latihan memerlukan energi minimal 10 dan kenyang minimal 10.
- Tidur adalah mode berkelanjutan sampai dibangunkan atau energi penuh. Saat tidur, nonaktifkan aksi selain bangunkan.
- Gunakan cooldown default 10 detik untuk makan, 30 detik bermain, 5 detik elus, dan 60 detik latihan. Simpan timestamp cooldown agar refresh tidak meresetnya.
- Berikan umpan balik ramah ketika aksi tidak tersedia. Hindari hukuman agresif atau pet mati karena pengguna tidak aktif.

## Skill pasif dan waktu

- Smart Companion: tampilkan idle secara tenang, tanpa membaca isi halaman, riwayat, atau data pribadi.
- Auto Sleep: opsional setelah 15 menit tanpa interaksi dengan widget; jangan memantau aktivitas keyboard global.
- Focus Mode: mode tenang dengan timer lokal yang pengguna mulai sendiri (default 25 menit).
- Break Reminder: pengingat opsional setelah sesi fokus selesai, hanya jika diaktifkan.
- Daily Reward: 10 koin dan 10 EXP sekali per tanggal lokal, klaim manual.
- Achievement: pencapaian interaksi pertama, level 10 dan level 25; tidak perlu jaringan.
- Evolution: Baby level 1–9, Rookie level 10–24, Champion level 25+. Gunakan label tahap sampai aset evolusi benar-benar tersedia; jangan mengarang file aset.

### Simulasi kebutuhan

Hitung selisih waktu dari `lastUpdatedAt`, bukan hanya jumlah tick timer. Batasi penurunan offline maksimal 8 jam per sesi pemulihan. Setiap 10 menit aktif: kenyang -2, energi -1, bahagia -1. Saat tidur, energi +5 per 10 menit, kenyang -1, bahagia tetap. Bangunkan otomatis saat energi 100. Bond tidak turun saat offline. Pertahankan sisa waktu interval agar refresh berulang tidak menghapus progres. Gunakan satu sumber state untuk menghindari penurunan ganda pada banyak tab; pada ekstensi gunakan pengelola state terpusat dan penyimpanan ekstensi.

## Prioritas mood

Jika ada aksi yang valid, tampilkan ekspresi aksi sementara (sekitar satu siklus animasi). Saat tidur, gunakan sleep. Setelah aksi selesai, tentukan mood dasar dalam urutan berikut:

1. Energi <= 20: tired.
2. Kenyang <= 15: angry.
3. Bahagia <= 25: sad.
4. Kenyang <= 35 atau energi <= 35: nervous.
5. Bahagia >= 85 dan bond >= 70: love secara sesekali.
6. Bahagia >= 75: smile secara sesekali.
7. Selain itu: idle.

Saat naik level, tampilkan jump lalu kembali ke mood dasar. Hindari antrean animasi tak terbatas; tangani pembatalan dan pembersihan timer saat widget dilepas.

## Privasi dan keamanan

- Semua data pet lokal secara default. Jangan mengirim data browsing atau statistik ke server tanpa persetujuan eksplisit.
- Jangan meminta izin membaca semua website jika pet hanya digunakan di dalam aplikasi sendiri.
- Jika ekstensi perlu tampil pada website, gunakan izin host minimum dan pilihan aktivasi yang jelas.
- Jangan mengambil kredensial, isi formulir, clipboard, atau riwayat browser.
- Notifikasi dan suara default nonaktif. Pengguna dapat menonaktifkan widget kapan saja.

## Kriteria penerimaan

- Widget dapat ditampilkan, dipindah, disembunyikan, dan dibuka lagi.
- Aset animasi lokal dapat diputar dengan transparansi; ekspresi berpindah sesuai aksi dan mood.
- Statistik, cooldown, reward, nama dan posisi bertahan setelah reload.
- EXP 100 menghasilkan kenaikan level dan sisa EXP yang benar.
- Pemulihan waktu offline tidak menghasilkan nilai di luar batas atau perubahan ganda lintas tab.
- Tidak ada error console dari player atau timer, dan widget tidak mengganggu halaman.
- Uji kegagalan aset, penyimpanan rusak, reload saat tidur, reduced motion, dan tampilan layar kecil.

## Hasil yang harus diberikan oleh agen implementasi

Kode yang terintegrasi dengan proyek aktual, daftar file yang dibuat/diubah, instruksi menjalankan build atau memasang ekstensi, dan hasil pengujian. Bila proyek belum tersedia, berikan rencana integrasi atau scaffold terpisah tanpa mengklaim sudah terpasang.

## Catatan instalasi

File ini adalah spesifikasi skill untuk agen coding/host yang mendukung `SKILL.md`, bukan ekstensi browser siap instal. Tempatkan sesuai konvensi skill pada platform agen yang digunakan. Untuk browser standar, agen harus terlebih dahulu menghasilkan aplikasi atau ekstensi yang berfungsi (misalnya `manifest.json`, JavaScript, CSS dan aset lokal), lalu memasangnya sesuai prosedur browser. Jangan mengklaim bahwa browser dapat memasang file Markdown secara langsung.
