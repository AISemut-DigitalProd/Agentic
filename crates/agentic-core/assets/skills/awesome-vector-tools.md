# Awesome Vector Tools (reference catalog)

Source: https://github.com/Vectosolve/awesome-vector-tools

Use to choose an SVG/vector workflow: raster tracing, optimization, editors, animation, and
format conversion. AISemut_Agentic already has a built-in SVG optimizer and detects `svgo`,
`potrace`, and `inkscape`.

## Flow
1. Check available tools via `vector_clis`/doctor; do not assume they are installed.
2. Use the built-in optimizer for safe SVG; use `svgo`/`potrace`/`inkscape` only
   after they are available and with user permission.
3. For image-to-vector, verify the result (closed paths, color, size) and do not
   claim print quality without preflight.
4. VectoSolve/MCP or external services only if configured by the user; do not send
   private assets without permission.
