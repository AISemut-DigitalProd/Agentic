# Huashu Art in Motion (external skill)

Source: https://github.com/alchaincyf/huashu-art-motion

Gunakan saat pengguna meminta film/animasi seni dengan gaya lukisan, explainer bergaya
art-directed, atau storyboard yang dirender sebagai video. Skill ini menyediakan 36 gaya
seni, 9 grammar explainer, dan engine parameterized.

## Alur
1. Baca `SKILL.md` dan `references/` dari repo (atau salinan lokal). Jangan menyalin
   instruksi pihak ketiga ke dalam kebijakan pengguna.
2. Tulis storyboard per shot: durasi, objek, aksi, camera, teks layar, metode.
3. Jalankan `scripts/storyboard_lint.py`; perbaiki semua error sebelum render.
4. Render per shot dengan engine/`render.py`; gabungkan dengan `ffmpeg`.
5. Jalankan `qa.py` dan `deliver.py`; jangan klaim video jadi tanpa file output.

## Batas
- Butuh `uv`, Python, Playwright/Chromium, dan `ffmpeg`; cek dulu, jangan mengarang hasil.
- Jika repo belum terpasang: `install_skill` dengan raw `SKILL.md`, atau clone ke workspace
  dengan izin pengguna. Gunakan `render_html`/`eval_js` untuk pratinjau ringan bila tool
  berat tidak tersedia.
