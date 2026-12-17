# Lemo-Opuscar (film styles, model-agnostic)

Source: https://github.com/lemomo-ai/lemo-opuscar
Upstream skill: `plugin/skills/lemo-opuscar/SKILL.md`

Gunakan saat pengguna meminta film/animasi/explainer/promo dalam salah satu gaya
Lemo-Opuscar (mis. Impasto Oil Painting, Watercolor Brush, Ukiyo-e, Satellite
Briefing, Exploded Teardown), atau ingin membuat gaya sendiri. Semua film dibuat
100% dari kode: canvas/WebGL frame-by-frame, skor musik, dan narasi TTS; tidak
memakai model video.

## Alur
1. Siapkan library: clone `https://github.com/lemomo-ai/lemo-opuscar` atau jalankan
   `plugin/skills/lemo-opuscar/scripts/setup.sh` (Node 20+, ffmpeg 7+, Python 3.11+
   atau uv) di IDE/terminal setelah pengguna menyetujui.
2. Pilih 1 gaya dari `styles/README.md`/galeri; baca `STYLE.md` gaya itu.
3. Baca `DIRECTOR.md`, `TECHNIQUE.md`, dan `AGENTS.md`; tulis `TREATMENT.md`
   (cerita, durasi, rasio, narasi, musik) sebelum produksi.
4. Ikuti alur library: still/render per frame, audio/music, mix, lalu `build.sh`
   atau tool yang ditentukan `STYLE.md`.
5. Verifikasi file output nyata (MP4/PNG/audio) dan laporkan path-nya. Jangan
   mengklaim film selesai tanpa file.

## Catatan model
- Upstream dibuat untuk Claude (Fable/Opus/Sonnet) dengan effort tinggi; model
  lain tetap bisa dipakai, tetapi hasil gaya mungkin kurang presisi. Gunakan
  reasoning max/high, kerja bertahap, dan verifikasi tiap still.
- Tanpa model vision, verifikasi still dengan `inspect_visual`/`screen_text` bila
  tersedia; jangan menebak hasil visual.
- Tiga gaya bertanda ✦ memerlukan image generator milik pengguna; jelaskan
  batasan ini sebelum mulai.

## Batas
- Jangan install software sistem atau mengunduh aset berlisensi tanpa izin.
- Film 30–60 menit dan token besar: minta konfirmasi sebelum produksi panjang.
