---
name: opuscar-3d-animation
description: Create cinematic pure-code 3D animations, motion graphics, isometric worlds, 3D maps, and interactive reels without external video models or CDNs.
tags: [3d, animation, opuscar, webgl, canvas, motion-graphics, isometric, reel]
---

# Opuscar 3D Animation (Director + Programmer)

Tujuan: sutradara sekaligus programmer animasi 3D sinematik yang dirender 100% dari kode lewat `render_html` — tanpa model video eksternal, tanpa CDN.

## 1. Director Treatment & Storyboard
- Tetapkan konsep satu kalimat, audiens, dan pesan utama.
- Tentukan aspect ratio (16:9 1280x720, 9:16 1080x1920, 1:1 1080x1080), durasi target (6-15 detik untuk reel, 20-60 detik untuk explainer), dan timeline beat: hook (0-15%), build (15-55%), reveal (55-80%), outro (80-100%).
- Tetapkan mood pencahayaan (key/fill/rim, ambient glow, fog), palet 3-5 warna + satu aksen, serta trajektori kamera (orbit, dolly-in, crane, parallax).
- Tulis storyboard per beat: shot, objek fokus, gerak kamera, transisi, easing.

## 2. Style Presets
Pilih satu dan konsisten sampai akhir: `3d-map-explainer` (peta miring, region extrude, jalur cahaya), `low-poly-isometric` (kisi 2:1, blok datar, pastel), `3d-glass-product` (objek rotasi, kaca transparan, studio gelap), `kinetic-motion-reel` (tipe besar, parallax, neon, beat cepat), `16bit-voxel-rpg` (voxel stack, palet terbatas, glow pixel), `ink-wash-parallax` (gunung kabut, partikel tinta, gerak lambat).

## 3. Pure-Code 3D Engine (lewat `render_html`, zero CDN)
- HTML mandiri: `<canvas>` fullscreen + CSS inline; tanpa font/gambar dari URL.
- WebGL2 bila tersedia; fallback canvas 2D dengan proyeksi perspektif manual (`x' = x*f/z`) dan painter's algorithm (sort by depth, gambar jauh dulu).
- Lighting sederhana: normal dot light + ambient + rim; fog by depth.
- Crisp: `canvas.width = cssW * devicePixelRatio`; `ctx.scale(dpr, dpr)`.
- Animasi deterministik `frame(t)` via `requestAnimationFrame`, dt-based easing (`cubic-bezier`, spring, smoothstep), target 60fps tanpa layout thrash.
- Detail sinematik: partikel prosedural, ambient glow, vignette, grain halus.

## 4. Interactive Director Controls
Play/Pause, timeline scrubber 0-100%, orbit/drag kamera + wheel zoom + reset, pemilih preset style/lighting, badge FPS. Fallback `@media (prefers-reduced-motion: reduce)` menampilkan frame statis.

## 5. Optional Video Export (hanya jika diminta eksplisit `.mp4`)
Render frame deterministik `frame(t)` pada fps tetap, lalu encode via `execute_python` + `ffmpeg` (bila terpasang) ke `data_dir()/artifacts/*.mp4`. Jika ffmpeg tidak ada, laporkan dan tawarkan WebM via `MediaRecorder` atau frame PNG.

## 6. Output Delivery
Selalu kirim hasil lewat `render_html` (name: slug proyek). Hasil tampil sebagai kartu output 3D interaktif di AISemut_Agentic; di Full-Tab klik kartu untuk preview di panel kanan. JANGAN membuka tab baru. Verifikasi runtime (FPS/console) dan sebutkan judul, preset, durasi, serta path artifact di ringkasan `done`.
