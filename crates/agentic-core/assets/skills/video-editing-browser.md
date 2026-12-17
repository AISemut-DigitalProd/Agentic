# Video Editing in Browser

Tujuan: mengedit video lewat editor web (CapCut/Canva/Clipchamp).

## Alur
1. Buka editor, tunggu timeline siap; gunakan `inspect_visual` untuk layout.
2. Impor media: jika dialog file native muncul, minta pengguna memilih file
   (agent tidak menebak path). File lokal juga bisa diakses via MCP filesystem.
3. Operasi timeline: potong (`Cmd+B`/split), trim tepi clip, hapus, susun urutan,
   tambah transisi/teks/audio. Verifikasi setiap perubahan via inspect_visual.
4. Preview 5-10 detik; cek sync audio dan teks tidak terpotong.
5. Ekspor (MP4 1080p), tunggu progres, verifikasi file ada di Downloads.

## Batas
- Jangan mengunduh materi berhak cipta tanpa izin.
- Untuk video panjang, kerjakan bertahap dan simpan project sebelum ekspor.
