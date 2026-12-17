# FIBO Structured Image

Gunakan action `fibo` untuk membuat atau memperbaiki prompt gambar JSON-native FIBO
(lighting, objects, aesthetics, camera) yang dapat dikirim ke Bria/Fal/Replicate atau
ComfyUI. Tanpa API key, action mengembalikan schema tervalidasi, bukan gambar.

## Alur
1. Tulis `prompt` singkat + `structured_prompt` jika memperbaiki.
2. Pilih `aspect_ratio` yang didukung; jangan mengarang atribut provider.
3. Jika tersedia API key (`BRIA_API_TOKEN`, `FAL_KEY`, `REPLICATE_API_TOKEN`), panggil
   provider dan verifikasi URL gambar; jika tidak, tampilkan JSON dan pratinjau
   `render_html` yang jelas sebagai schema-only.
4. Jangan mengklaim gambar dihasilkan bila respons tidak berisi image URL.
