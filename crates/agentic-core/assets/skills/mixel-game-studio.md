# Mixel Studio / Mixel Desktop (external skill pack)

Source: https://github.com/mixel-games/mixel-desktop
Skill/install: https://mixel.games/SKILL.md

Gunakan saat pengguna membangun game 2D/3D web, avatar 3D, multiplayer room
loopback, atau ingin memakai Mixel Studio dari AISemut_Agentic IDE. Mixel menyediakan
87 skill game-craft, template 3D toy, `tuning.json`, dan export HTML/ZIP/itch.io.

## Alur di AISemut_Agentic IDE
1. Baca `https://mixel.games/SKILL.md` dan cek lisensi/repo sebelum memasang.
2. Pasang skill pack dengan `npx @mixel/cli setup` di terminal IDE bila pengguna
   menyetujui; jangan menjalankan installer tanpa izin.
3. Untuk menghubungkan folder proyek ke Studio: `npx @mixel/cli bridge --dir .`
   (outbound HTTPS; tidak membuka port inbound).
4. Kerjakan proyek di workspace IDE; gunakan terminal/`run_code` untuk build,
   lalu verifikasi file HTML/JS dan preview lokal.
5. Export sesuai kebutuhan (HTML/ZIP/itch.io); jangan mengklaim publish berhasil
   tanpa bukti file/URL.

## Batas
- Jangan mengunduh atau menjalankan paket pihak ketiga tanpa izin; verifikasi
  sumber, versi, dan lisensi.
- Jangan mengirim kredensial/aset privat ke layanan Mixel tanpa persetujuan.
- Jika `npx`/Node tidak tersedia, laporkan dan berikan langkah instalasi; jangan
  mengarang hasil build.
