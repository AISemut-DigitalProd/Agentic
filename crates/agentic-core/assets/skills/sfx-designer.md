---
name: sfx-designer
description: Design and synthesize procedural sound effects (SFX), UI micro-sounds, game audio, foley, and cinematic impacts using pure Web Audio API or Python WAV synthesis without external audio files.
tags: [sfx, audio, sound-design, web-audio, synth, game-audio, foley, wav]
---

# SFX Designer (Procedural Sound Effects & Audio Studio)

Use this skill when the user requests sound effects (SFX), UI micro-sounds, game audio, foley, whoosh/riser transitions, or an interactive soundboard — **without external `.mp3`/`.wav` assets and without CDNs**.

## 1. Brief & Sound Specification
Define each SFX's parameters before writing code:
- **Category**: UI (`click`, `hover`, `toggle`, `success`, `error`, `notification`), Game (`jump`, `coin`, `laser`, `powerup`, `hit`, `explosion`, `footstep`), or Cinematic (`whoosh`, `riser`, `impact`, `stinger`, `ambient`).
- **Duration & Envelope (ADSR)**: fast attack (`0.002–0.015s`), decay/release using `exponentialRampToValueAtTime` to `0.0001` (avoid `0` to prevent errors/pops).
- **Pitch & Filter Contour**: pitch drop for laser/impact, rising pitch sweep for coin/powerup/riser, noise + `BiquadFilterNode` (`bandpass`/`lowpass`) for whoosh, explosions, and foley.
- **Loudness Safety**: always add a master `GainNode` + `DynamicsCompressorNode` to avoid clipping.

## 2. Interactive SFX Studio via `render_html` (Right Output Panel)
When the user wants to listen to, experiment with, or download SFX:
1. Build a standalone HTML page via `render_html` (it will appear as an inline output card in AISemut_Agentic and open in the right Output Panel when clicked; DO NOT open a new tab).
2. Initialize `AudioContext` lazily on user click interaction (`if (ctx.state === 'suspended') await ctx.resume()`).
3. Include:
   - **Soundboard pads** to play each SFX with one click.
   - Real-time **Parameter controls** (Pitch, Duration, Filter Cutoff, Resonance, Decay, Volume, Mute).
   - **Waveform/spectrum visualizer** (`AnalyserNode` + `<canvas>` 60fps, respect `prefers-reduced-motion`).
   - **Local WAV export**: re-render via `OfflineAudioContext` into a 16-bit PCM RIFF `.wav` Blob ready to download directly from the browser, with no server/CDN.
4. Make sure all one-shot nodes are cleaned up (`osc.stop(...)` + disconnect on `onended`) to avoid memory leaks.

## 3. Batch WAV File Synthesis via `execute_python` (Optional)
If the user asks for a package of `.wav` files directly on disk/workspace:
- Use standard Python (`math`, `random`, `struct`, `wave`) at 44.1 kHz 16-bit mono/stereo with peak normalization (`-1 dBFS`) and 5 ms click-free fade-in/fade-out.
- Convert to `.mp3`/`.ogg` only if requested and `ffmpeg` is available; report the resulting file paths explicitly.
