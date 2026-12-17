# Canva Slides Without AI Credits

Canva's `generate-design` and `create-design` use AI generation and fail with
`credit_quota_exceeded` when the account's AI credits are exhausted. Do not keep
retrying them.

## Credit-safe workflow
1. `search-designs` for an existing deck with the target size/style/page count.
2. `copy-design` it into a new design (no AI credits).
3. `read-design` with `open_transaction: true`; save page ids + transaction id.
4. `edit-design` with small batches (<= 50 ops) to replace text, shapes, images.
   Use `keep_open` between batches and `commit` at the end.
5. For visuals: create HTML locally (`render_html` + `export_image`), then upload
   through Canva (create-upload-url or the editor) and place with `edit-design`.
6. Verify with `read-design`; never leave a transaction uncommitted.

## If no template exists
Build the deck as HTML with `render_html` (1280x720), export PDF/PNG, and either
upload it to Canva manually or present it as a local deck. This is still faster
than fighting AI credit limits.

## Pitfalls
- Text resize ops: width only; Canva computes height.
- Never paste 700 ops in one tool call; batch 5-10 slides.
- AI credits are separate from normal Canva design editing/export.
