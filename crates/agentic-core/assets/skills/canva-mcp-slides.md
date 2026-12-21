# Canva Slides via MCP

IMPORTANT: `generate-design`/`create-design` consume Canva AI credits. If you see `credit_quota_exceeded`, stop and switch to skill `canva-credit-safe-slides` (search-designs -> copy-design -> edit-design). Never retry AI generation.

Goal: create a native (editable) Canva deck via Canva MCP.

## Sequence
1. `list_mcp` then `mcp_tools server="canva"`. If not yet authorized, run the
   OAuth flow (browser) and ask the user to approve once.
2. `create-design` / `generate-design` with a complete brief: number of slides,
   size 1920x1080, colors, fonts, outline per slide. For brand templates use
   `search-brand-templates` + `create-design-from-brand-template` (Pro/Enterprise).
3. Design generation is async: save the job id, poll until success, then open
   `edit_url` in Canva for inspection.
4. `read-design` to check content/geometry; `edit-design` for small batch
   changes (<=180 operations), commit the transaction when done.
5. `export-design` in pdf/png/pptx format; verify the file and link it to the user.

## Fallback
If MCP is not connected, use skill `canva-slide-edit` (manual UI) or
`render_html` + `export_pdf` for a local deck, then upload to Canva.

## Quality
- One message per slide; body text >=24px, titles 48-70px.
- Max 2 fonts, 3 colors, 64-96px margins, high contrast.
- Do not auto-commit edit transactions that have not been verified.
