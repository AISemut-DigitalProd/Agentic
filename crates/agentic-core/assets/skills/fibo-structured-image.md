# FIBO Structured Image

Use the `fibo` action to create or refine JSON-native FIBO image prompts
(lighting, objects, aesthetics, camera) that can be sent to Bria/Fal/Replicate or
ComfyUI. Without an API key, the action returns a validated schema, not an image.

## Flow
1. Write a short `prompt` + `structured_prompt` if refining.
2. Choose a supported `aspect_ratio`; do not make up provider attributes.
3. If an API key is available (`BRIA_API_TOKEN`, `FAL_KEY`, `REPLICATE_API_TOKEN`), call
   the provider and verify the image URL; if not, show the JSON and a clear
   `render_html` preview as schema-only.
4. Do not claim an image was generated if the response contains no image URL.
