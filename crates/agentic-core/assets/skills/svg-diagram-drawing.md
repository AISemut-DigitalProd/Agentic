# SVG & Canvas Drawing

Goal: draw crisp diagrams/illustrations directly on the page.

## Rules
1. Use `render_html` with `<svg viewBox="0 0 1280 720">` for diagrams.
2. Define a palette of 3-5 colors; stay consistent across fill, stroke, text.
3. Use a grid and alignment: boxes 160x80, gap 32, 12-16px corners.
4. Arrows use `<marker>` markers; labels centered on lines, font >= 16px.
5. For interactive canvas use `eval_js` + `getContext('2d')`, store
   state in global variables so it can be changed in the next step.
6. Verify with `inspect_visual`; export `export_image`/`export_pdf`.

## Prohibitions
- Do not load images/fonts from URLs that are not guaranteed to be available.
- Do not stack text over shapes without sufficient contrast.
