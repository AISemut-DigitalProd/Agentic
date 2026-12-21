# Vector Illustration (SVG)

Goal: create/edit precise vector illustrations.

## Flow
1. `render_html` with `<svg viewBox="0 0 1280 720">`; all shapes inline.
2. Use `<path d="M... C...">` for Bezier curves; `<g>` + `transform` for groups.
3. For a programmatic pen tool, create a JS helper `window.vec.addPath(points, style)` that
   generates `d` from cubic segments; expose node updates via `eval_js`.
4. Consistency: 8px grid, 2-6px strokes, fill/outline from the same palette.
5. Verify `inspect_visual`; export `export_image` (PNG) or save `.svg` via
   filesystem MCP / a download link on the page.

## Quality
- Avoid accidental self-intersecting paths; close shapes with `Z`.
- Use unique ids and named groups so they are easy to edit again.
