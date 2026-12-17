---
name: sfx-designer
description: Design and synthesize procedural sound effects (SFX), UI micro-sounds, game audio, foley, and cinematic impacts using pure Web Audio API or Python WAV synthesis without external audio files.
tags: [sfx, audio, sound-design, web-audio, synth, game-audio, foley, wav]
---

# SFX Designer (Procedural Sound Effects & Audio Studio)

Gunakan skill ini saat pengguna meminta efek suara (SFX), UI micro-sounds, audio game, foley, transisi whoosh/riser, atau soundboard interaktif — **tanpa aset `.mp3`/`.wav` eksternal dan tanpa CDN**.

## 1. Brief & Spesifikasi Suara
Tentukan parameter tiap SFX sebelum menulis kode:
- **Kategori**: UI (`click`, `hover`, `toggle`, `success`, `error`, `notification`), Game (`jump`, `coin`, `laser`, `powerup`, `hit`, `explosion`, `footstep`), atau Sinematik (`whoosh`, `riser`, `impact`, `stinger`, `ambient`).
- **Durasi & Envelope (ADSR)**: attack cepat (`0.002–0.015s`), decay/release memakai `exponentialRampToValueAtTime` ke `0.0001` (hindari `0` agar tidak error/pop).
- **Kontur Pitch & Filter**: pitch drop untuk laser/impact, pitch sweep naik untuk coin/powerup/riser, noise + `BiquadFilterNode` (`bandpass`/`lowpass`) untuk whoosh, ledakan, dan foley.
- **Keselamatan Loudness**: selalu pasang master `GainNode` + `DynamicsCompressorNode` agar tidak clipping.

## 2. Interactive SFX Studio via `render_html` (Output Panel Kanan)
Saat pengguna ingin mendengarkan, bereksperimen, atau mengunduh SFX:
1. Bangun halaman HTML mandiri lewat `render_html` (akan tampil sebagai kartu output inline di AISemut_Agentic dan terbuka di Panel Output kanan saat diklik; JANGAN buka tab baru).
2. Inisialisasi `AudioContext` secara lazy pada interaksi klik pengguna (`if (ctx.state === 'suspended') await ctx.resume()`).
3. Sertakan:
   - **Soundboard pads** untuk memutar setiap SFX dengan satu klik.
   - **Parameter controls** real-time (Pitch, Duration, Filter Cutoff, Resonance, Decay, Volume, Mute).
   - **Visualizer waveform/spektrum** (`AnalyserNode` + `<canvas>` 60fps, hormati `prefers-reduced-motion`).
   - **Export WAV lokal**: render ulang via `OfflineAudioContext` menjadi PCM 16-bit RIFF `.wav` Blob siap unduh langsung dari browser, tanpa server/CDN.
4. Pastikan semua node one-shot dibersihkan (`osc.stop(...)` + disconnect saat `onended`) agar tidak terjadi memory leak.

## 3. Sintesis Batch File WAV via `execute_python` (Opsional)
Jika pengguna meminta paket file `.wav` langsung di disk/workspace:
- Gunakan Python standar (`math`, `random`, `struct`, `wave`) pada 44.1 kHz 16-bit mono/stereo dengan normalisasi puncak (`-1 dBFS`) dan fade-in/fade-out 5 ms bebas klik.
- Konversi ke `.mp3`/`.ogg` hanya jika diminta dan `ffmpeg` tersedia; laporkan path file hasil secara eksplisit.
