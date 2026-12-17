# Motion Animation

Tujuan: membuat animasi web/vektor dan mengekspornya.

## Pilihan
1. CSS/JS di `render_html`: keyframes, `requestAnimationFrame`, easing
   (`cubic-bezier(.22,1,.36,1)`), durasi 300-900ms untuk UI, 1-3s untuk explainer.
2. SVG SMIL/CSS untuk ilustrasi bergerak; jaga 60fps, hindari layout thrash.
3. Timeline: tentukan start/end, stagger 60-120ms, overshoot halus.

## Rekaman
- Untuk ekspor video, buat canvas deterministik yang menggambar frame dari `t`.
- Rekam dengan `canvas.captureStream(30)` + `MediaRecorder` (VP9/WebM), mulai,
  jalankan 3-8 detik, stop, lalu buat link download blob dan klik.
- Verifikasi hasil dengan membuka file di Downloads; sebutkan path di `done`.

## Kualitas
- Satu fokus gerak per scene; sisakan ruang aman; teks tetap terbaca.
- Sediakan fallback `prefers-reduced-motion` untuk animasi web.
