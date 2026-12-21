# Artifact Export

Goal: produce real deliverables from browser work.

## Actions
- `render_html` {html, name}: save standalone HTML and show it as an inline output card (preview in the right panel).
- `export_pdf` {name}: PDF of the active page to the artifacts folder.
- `export_image` {name}: PNG of the active page viewport.
- `save_page_as`/`export_pdf` are also available manually in the File menu.

## Rules
1. Include inline CSS; do not rely on CDNs.
2. Slide size 1280x720 (16:9) or 1080x1350 (portrait).
3. After rendering, check `inspect_visual`, then export.
4. Report the resulting file path in the `done` summary.
