# Slide Deck Design (HTML/SVG)

Goal: create a tidy, modern presentation deck ready for PDF/PNG export.

## Flow
1. Define the audience, main message, and 3-6 slides. One slide = one idea.
2. Use `render_html` with standalone HTML (no external assets): 16:9,
   `@page { size: 1280px 720px; margin: 0 }`, system-ui font.
3. For large decks (15–30 slides), send the first batch with `render_html`
   (same `name`, `mode: "replace"`), then add following slides with
   `render_html` (SAME `name`, `mode: "append"`). Do not create duplicate
   cards (`-v2`, `-part2`); all slides stay in 1 final output card
   updated in-place. Use CSS `content-visibility: auto` per slide so
   rendering stays smooth; total HTML max 2 MiB.
4. Each slide: bold title (44-64px), subtitle 20-24px, body 18-22px,
   padding 72-96px, max 2 accent colors.
5. Hierarchy: big numbers for statistics, generous whitespace, 12-column grid.
6. Avoid busy gradients, heavy shadows, excessive emoji, and text < 16px.
7. After rendering: `inspect_visual`, fix overlaps, then
   `export_pdf` and `export_image`.

## Quality checklist
- Text contrast >= 4.5:1; titles are not clipped.
- No elements outside the viewport; consistent margins.
- One message per slide; max 5 bullets.
- Slide numbers and deck name consistent across all pages.
