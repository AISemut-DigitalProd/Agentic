# Motion Animation

Goal: create web/vector animations and export them.

## Options
1. CSS/JS in `render_html`: keyframes, `requestAnimationFrame`, easing
   (`cubic-bezier(.22,1,.36,1)`), duration 300-900ms for UI, 1-3s for explainers.
2. SVG SMIL/CSS for moving illustrations; keep 60fps, avoid layout thrash.
3. Timeline: define start/end, stagger 60-120ms, smooth overshoot.

## Recording
- For video export, create a deterministic canvas that draws frames from `t`.
- Record with `canvas.captureStream(30)` + `MediaRecorder` (VP9/WebM), start,
  run for 3-8 seconds, stop, then create a blob download link and click it.
- Verify the result by opening the file in Downloads; mention the path in `done`.

## Quality
- One motion focus per scene; leave safe space; keep text readable.
- Provide a `prefers-reduced-motion` fallback for web animations.
