# Lemo-Opuscar (film styles, model-agnostic)

Source: https://github.com/lemomo-ai/lemo-opuscar
Upstream skill: `plugin/skills/lemo-opuscar/SKILL.md`

Use when the user requests a film/animation/explainer/promo in one of the
Lemo-Opuscar styles (e.g. Impasto Oil Painting, Watercolor Brush, Ukiyo-e, Satellite
Briefing, Exploded Teardown), or wants to create a custom style. All films are made
100% from code: canvas/WebGL frame-by-frame, music score, and TTS narration; no
video models are used.

## Flow
1. Prepare the library: clone `https://github.com/lemomo-ai/lemo-opuscar` or run
   `plugin/skills/lemo-opuscar/scripts/setup.sh` (Node 20+, ffmpeg 7+, Python 3.11+
   or uv) in the IDE/terminal after the user approves.
2. Pick 1 style from `styles/README.md`/the gallery; read that style's `STYLE.md`.
3. Read `DIRECTOR.md`, `TECHNIQUE.md`, and `AGENTS.md`; write `TREATMENT.md`
   (story, duration, ratio, narration, music) before production.
4. Follow the library flow: still/render per frame, audio/music, mix, then `build.sh`
   or the tool specified by `STYLE.md`.
5. Verify real output files (MP4/PNG/audio) and report their paths. Do not
   claim the film is finished without files.

## Model notes
- Upstream is built for Claude (Fable/Opus/Sonnet) with high effort; other models
  can still be used, but style results may be less precise. Use
  max/high reasoning, work in stages, and verify each still.
- Without a vision model, verify stills with `inspect_visual`/`screen_text` if
  available; do not guess visual results.
- Three styles marked ✦ require the user's own image generator; explain
  this limitation before starting.

## Limits
- Do not install system software or download licensed assets without permission.
- 30–60 minute films and large token usage: ask for confirmation before long production.
