---
name: paperbanana
description: Automate publication-quality academic diagrams, architecture figures, and scientific plots using the 5-agent PaperBanana workflow (Retriever, Planner, Stylist, Visualizer, Critic) with NeurIPS/ICML aesthetic standards.
tags: [paperbanana, academic, diagram, paper, neurips, icml, figure, svg, illustration, plot]
---

# PaperBanana (Academic Figures & Plots)

Two modes. Choose according to `[PREFLIGHT]` — do not guess.

## Mode A — Local runner (`paperbanana=installed`)
If `[PREFLIGHT]` shows `paperbanana=installed`, call the `paperbanana` tool:
```json
{"action":"paperbanana","content":"<metodologi lengkap>","caption":"Figure 1: Overview of ...","task":"diagram","aspect_ratio":"16:9","name":"fig-overview","max_critic_rounds":2,"num_candidates":1}
```
- `content` = methodology text (required); `caption` = visual intent (required).
- `task`: `diagram` | `plot`; `aspect_ratio`: `21:9|16:9|3:2|4:3`.
- The PNG result appears in the right Output Pane as a `diagram` card (white paper framing, zoom, PNG download).
- DO NOT make up results; read the observation. Reuse the same `name` to update the card.

## Mode B — Built-in 5-Stage SVG Pipeline (`paperbanana=builtin-svg` or when editable SVG is needed)
If the local repo is not installed or the user wants editable vector SVG, DO NOT retry the `paperbanana` tool. Run this pipeline directly via `render_html`:

1. **Retriever** — recall structure/layout conventions for the paper domain: Transformer (repeated blocks + residual), Pipeline (left→right stages), System (components + boundary), Graph (nodes/edges), Plot (axes + legend + units). Pick the pattern most common in NeurIPS/ICML.
2. **Planner** — decompose the methodology into numbered stages, module boundaries, dataflow arrows, inputs/outputs, and hierarchy (encoder→latent→decoder, etc.). In Orchestrator mode you may `delegate_task(role="planner")` to break down the methodology.
3. **Stylist (NeurIPS/ICML 2025)** — publication canvas `#FFFFFF`; soft pastel fills (`#EEF4FF`, `#F3EEFF`, `#ECFDF5`, `#FFF7ED`) with crisp 1.5–2px borders (`#334155`/`#2563EB`/`#7C3AED`); sans-serif typography `#0F172A` (titles 20–24px, labels 13–15px); clean orthogonal/curved arrows using `<marker>` arrowheads; zero overlapping text; caption `Figure 1: ...`.
4. **Visualizer** — render standalone SVG via `render_html` (zero CDN, `<svg viewBox="0 0 1280 720">` or the requested ratio). Appears as an inline Output Card → right Preview Pane. Include SVG/PNG download buttons (Blob + `toDataURL`), do not open a new tab.
5. **Critic** — score faithfulness (are the stages/methodology correct), conciseness (no decorative elements), readability (labels >= 13px, generous spacing), aesthetics (alignment, consistent palette). Fix in-place with `render_html` using the SAME `name` (no duplicate card), then verify again.

## Quality rules
- One idea per figure; maximum ~10 modules per diagram.
- All arrows have a clear direction; inputs/outputs are labeled.
- Text must not overflow boxes or overlap each other.
- Caption below the figure, not inside the plot area.
- Final output: mention title, task, aspect ratio, and artifact path in `done`.
