# Brush Painting on Canvas

Goal: draw brush/raster illustrations programmatically.

## Setup
1. `render_html` page with a fullscreen `<canvas>` and script:
   `window.strokes=[]; window.draw=function(s){...}`.
2. Scale by devicePixelRatio for sharp results: canvas.width = cssW * dpr.
3. Expose API: `window.brush = {stroke(points, color, width, alpha), clear(), undo()}`.
4. Smoothing: draw segments with `quadraticCurveTo` at midpoints; lineCap/join round.
5. Brush variation: layered opacity, small jitter, dot texture for pencil.

## Painting with the agent
- Call `eval_js`: `window.brush.stroke([[x,y],...], '#hex', 8, 0.9)`.
- Compose the image from several strokes; mirror/rotate for symmetry.
- Verify with `inspect_visual`, fix positions, then `export_image`.

## Quality
- Palette of 3-5 colors; contrasting background; rule-of-thirds composition.
- Do not stack repeated dark strokes until the color turns to mud.
