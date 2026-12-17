# Brush Painting on Canvas

Tujuan: menggambar brush/ilustrasi raster secara programatik.

## Setup
1. `render_html` halaman dengan `<canvas>` fullscreen dan skrip:
   `window.strokes=[]; window.draw=function(s){...}`.
2. Skala devicePixelRatio agar hasil tajam: canvas.width = cssW * dpr.
3. Ekspos API: `window.brush = {stroke(points, color, width, alpha), clear(), undo()}`.
4. Smoothing: gambar segmen dengan `quadraticCurveTo` di titik tengah; lineCap/join round.
5. Variasi brush: opacity berlapis, jitter kecil, tekstur titik untuk pencil.

## Melukis dengan agent
- Panggil `eval_js`: `window.brush.stroke([[x,y],...], '#hex', 8, 0.9)`.
- Susun gambar dari beberapa stroke; mirror/rotate untuk simetri.
- Verifikasi dengan `inspect_visual`, perbaiki posisi, lalu `export_image`.

## Kualitas
- Palet 3-5 warna; latar kontras; komposisi rule-of-thirds.
- Jangan menumpuk stroke gelap berulang hingga warna menjadi lumpur.
