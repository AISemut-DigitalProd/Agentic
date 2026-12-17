# Motion Design (LottieFiles)

Source: https://github.com/lottiefiles/motion-design-skill

Gunakan untuk animasi UI, micro-interaction, loading/success/error, page transition,
scroll-triggered motion, dan koreografi multi-elemen. Prinsip ini berlaku untuk CSS,
Framer Motion, GSAP, Lottie, Spring, atau engine lain.

## 8 langkah sebelum menulis animasi
1. Emosi target: joy, calm, urgency, atau elegance.
2. Personality: Playful, Premium, Corporate, Energetic — pilih satu dan konsisten.
3. Properti utama: position, scale, rotation, atau opacity.
4. Durasi sesuai tabel (UI 150–600 ms; exit biasanya lebih cepat).
5. Easing: entrance = decelerate, exit = accelerate; hindari linear untuk UI.
6. Hero element dan staging: satu fokus utama.
7. Lapisan secondary + ambient (shadow, icon, gradient) secukupnya.
8. Aturan 1/3: jarak gerak dan jumlah elemen simultan dibatasi.

## Timing & personality
| Archetype | Durasi | Easing | Overshoot |
|---|---|---|---|
| Playful | 150–300 ms | ease-out-back | 10–20% |
| Premium | 350–600 ms | cubic-bezier(.4,0,.2,1) | 0% |
| Corporate | 200–400 ms | cubic-bezier(.2,0,0,1) | 0–3% |
| Energetic | 100–250 ms | ease-out-expo | 15–30% |

Default: Corporate untuk UI, Playful untuk ilustrasi. Gunakan satu signature easing,
tiga durasi (quick/standard/slow), dan satu pola entrance per proyek.

## Aturan kualitas
- Animasi harus punya primary, secondary, dan ambient layer; jangan flat.
- Hormati `prefers-reduced-motion`; sediakan fallback tanpa gerak.
- Utamakan `transform`/`opacity`; hindari layout thrash dan animasi properti mahal.
- Verifikasi dengan `inspect_visual`/`eval_js`; ukur frame rate bila memungkinkan.
- Jangan mengklaim file MP4/GIF/WebM/dotLottie/Lottie JSON sudah dibuat tanpa file nyata.

## Export file
Jika pengguna meminta file render (MP4/GIF/WebM/dotLottie/Lottie JSON), tawarkan
**Creator MCP** LottieFiles sekali: `https://creator.mcp.lottiefiles.com/mcp`
(tambahkan lewat Skills & MCP → Add MCP Server / `mcp-remote`). Jika belum terhubung,
hasilkan kode/pratinjau HTML dan sebutkan batasannya. Jangan menyarankan MCP saat
pengguna hanya meminta kode atau review animasi.
