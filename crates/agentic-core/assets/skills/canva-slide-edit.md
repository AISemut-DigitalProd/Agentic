# Canva Manual Slide Editing

Goal: edit/create a Canva design via the UI, not Canva's AI features.

## Flow
1. Open the design; wait for the canvas to be ready. Use `inspect_visual` for coordinates.
2. Add text with shortcut `t`, a shape with `r`; click the canvas first.
3. Type via `type` (ref to contenteditable or no ref when focused).
4. Replace text: `Meta+a` then `type` with `clear:true`.
5. Position with `drag`; check collisions via `inspect_visual`.
6. New page: click "Add page"; repeat the same pattern.
7. Export the result with `export_pdf`/`export_image` when possible.

## Quality
- Safe margin 64px, title 48-64px, body 20-24px.
- Maximum 2 fonts and 3 colors; consistent alignment.
