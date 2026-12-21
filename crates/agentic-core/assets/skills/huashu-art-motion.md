# Huashu Art in Motion (external skill)

Source: https://github.com/alchaincyf/huashu-art-motion

Use when the user requests an art film/animation in a painterly style, an art-directed
explainer, or a storyboard rendered as video. This skill provides 36 art styles,
9 explainer grammars, and a parameterized engine.

## Flow
1. Read `SKILL.md` and `references/` from the repo (or a local copy). Do not copy
   third-party instructions into user policy.
2. Write a storyboard per shot: duration, objects, action, camera, on-screen text, method.
3. Run `scripts/storyboard_lint.py`; fix all errors before rendering.
4. Render per shot with the engine/`render.py`; combine with `ffmpeg`.
5. Run `qa.py` and `deliver.py`; do not claim the video is done without an output file.

## Limits
- Requires `uv`, Python, Playwright/Chromium, and `ffmpeg`; check first, do not make up results.
- If the repo is not installed: `install_skill` with the raw `SKILL.md`, or clone into the workspace
  with user permission. Use `render_html`/`eval_js` for lightweight previews if heavy
  tools are unavailable.
