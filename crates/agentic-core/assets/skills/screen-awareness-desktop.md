# Screen Awareness & Desktop Mouse

Tujuan: memahami seluruh layar tanpa vision dan mengendalikan mouse OS.

## Membaca layar
1. Panggil `screen_text` setiap kali butuh tahu isi layar. Hasilnya: ukuran layar,
   app terdepan, posisi kursor, path screenshot, dan teks OCR tesseract.
2. Gunakan teks OCR + koordinat untuk menemukan tombol/menu. Jika OCR kosong,
   minta pengguna mengizinkan berbagi layar (portal GNOME) untuk AISemut_Agentic.
3. Untuk halaman web, prioritaskan konteks DOM/ref dan `inspect_visual`; OCR layar
   adalah fallback untuk app native/dialog OS.

## Mouse OS
- `desktop_move {x,y}` memindah kursor ke koordinat global (titik, origin kiri-atas).
- `desktop_click {x,y,double}` klik kiri; `double:true` untuk double-click.
- `desktop_scroll {dy}` scroll jendela di bawah kursor (positif ke atas).
- Selalu `screen_text` sebelum klik; verifikasi hasil dengan `screen_text` lagi.
- Jangan klik hapus/bayar/instal tanpa konfirmasi pengguna (`ask_user`).

## Keyboard OS
- `desktop_focus {app}` fokuskan aplikasi native (nama atau bundle id) sebelum mengetik.
- `desktop_type {text}` mengetik Unicode apa pun di app terdepan (jalur clipboard; `restore_clipboard:false` bila teks perlu tetap di clipboard).
- `desktop_key {key,mods}` satu tombol + modifier, mis. `{key:"t",mods:["cmd"]}`, `{key:"return"}`, `{key:"tab",mods:["shift"]}`.
- Urutan aman: `desktop_focus` → `screen_text` → klik/ketik → `screen_text` untuk verifikasi.

## Batas
- Koordinat desktop berbeda dari koordinat viewport web (`click_xy`).
- Multi-monitor: screen_text mencakup display utama; konfirmasi posisi window.
