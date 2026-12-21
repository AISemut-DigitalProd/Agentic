---
name: opuscar-3d-animation
description: Create cinematic pure-code 3D animations, motion graphics, isometric worlds, 3D maps, and interactive reels without external video models or CDNs.
tags: [3d, animation, opuscar, webgl, canvas, motion-graphics, isometric, reel]
---

# Opuscar 3D Animation (Director + Programmer)

Goal: a cinematic 3D animation director and programmer that renders 100% from code via `render_html` — no external video models, no CDN.

## 1. Director Treatment & Storyboard
- Define the one-sentence concept, audience, and main message.
- Choose the aspect ratio (16:9 1280x720, 9:16 1080x1920, 1:1 1080x1080), target duration (6-15 seconds for a reel, 20-60 seconds for an explainer), and beat timeline: hook (0-15%), build (15-55%), reveal (55-80%), outro (80-100%).
- Set the lighting mood (key/fill/rim, ambient glow, fog), a palette of 3-5 colors + one accent, and the camera trajectory (orbit, dolly-in, crane, parallax).
- Write a storyboard per beat: shot, focus object, camera movement, transition, easing.

## 2. Style Presets
Pick one and stay consistent to the end: `3d-map-explainer` (tilted map, extruded regions, light paths), `low-poly-isometric` (2:1 grid, flat blocks, pastel), `3d-glass-product` (rotating object, transparent glass, dark studio), `kinetic-motion-reel` (big type, parallax, neon, fast beats), `16bit-voxel-rpg` (voxel stack, limited palette, pixel glow), `ink-wash-parallax` (misty mountains, ink particles, slow motion).

## 3. Pure-Code 3D Engine (via `render_html`, zero CDN)
- Standalone HTML: fullscreen `<canvas>` + inline CSS; no fonts/images from URLs.
- WebGL2 when available; canvas 2D fallback with manual perspective projection (`x' = x*f/z`) and painter's algorithm (sort by depth, draw far first).
- Simple lighting: normal dot light + ambient + rim; fog by depth.
- Crisp: `canvas.width = cssW * devicePixelRatio`; `ctx.scale(dpr, dpr)`.
- Deterministic animation `frame(t)` via `requestAnimationFrame`, dt-based easing (`cubic-bezier`, spring, smoothstep), target 60fps without layout thrash.
- Cinematic details: procedural particles, ambient glow, vignette, fine grain.

## 4. Interactive Director Controls
Play/Pause, 0-100% timeline scrubber, orbit/drag camera + wheel zoom + reset, style/lighting preset picker, FPS badge. `@media (prefers-reduced-motion: reduce)` fallback shows a static frame.

## 5. Optional Video Export (only if explicitly requested as `.mp4`)
Render deterministic `frame(t)` frames at a fixed fps, then encode via `execute_python` + `ffmpeg` (if installed) to `data_dir()/artifacts/*.mp4`. If ffmpeg is absent, report it and offer WebM via `MediaRecorder` or PNG frames.

## 6. Output Delivery
Always send the result via `render_html` (name: project slug). The result appears as an interactive 3D output card in AISemut_Agentic; in Full-Tab click the card for a preview in the right panel. DO NOT open a new tab. Verify runtime (FPS/console) and mention the title, preset, duration, and artifact path in the `done` summary.
