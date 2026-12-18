# Rencana: Agentic vs Hermes Agent

Tanggal: 2026-12-18

## Arah

Hermes Agent kuat di terminal, chat lewat banyak aplikasi pesan, dan belajar skill dari percakapan. Agentic punya browser yang benar-benar dipakai (tab, sesi login, DOM) dan kontrol desktop Linux. Semua fitur di rencana ini sengaja memakai keunggulan itu, ditambah mode parental sebagai pembeda pasar.

Urutan pengerjaan:

| Fase | Fitur | Alasan |
|---|---|---|
| 1 | H1, H3, H2 | Langsung menekan biaya tanpa mengubah UI |
| 2 | F1 Model teks bisa melihat | Dasarnya sudah ada di `agentic-linux/src/vision` |
| 3 | F8 dan H14 | Putar ulang dan rollback, pondasi laporan parental |
| 4 | F9 dan H18 | Mode parental dan profil, pembeda utama |
| 5 | F3, H9, H10 | Belajar dengan dicontohkan dan kurator skill |
| 6 | H11, H12 | Gateway pesan dan jadwal tanpa LLM, dipakai F6 dan F9 |
| 7 | F4, F6, H15 | Akun login, pemantau halaman, brankas |
| 8 | F2, F5, F7, H16, H17 | Audio, desktop, hemat sumber daya, dokumen |
| 9 | H4 sampai H8, H13, H19 sampai H22 | Sisanya |

Aturan untuk semua fase: tanpa komentar di file mana pun, setiap file kode di bawah 200 baris, konstanta bernama, dan tes di `crates/*/tests` untuk setiap logika baru.

## F1. Model teks bisa melihat

Sudah ada: OCR (`agentic-linux/src/ocr`), peta visual (`vision/scene.rs`, `grid.rs`, `shape.rs`), dan `describe_image`.

### F1a. Penomoran elemen

- Saat mengambil snapshot halaman, setiap elemen interaktif yang terlihat (tombol, link, input, select) diberi nomor urut dan kotak pembatas.
- Model menerima daftar ringkas: `14 [button] "Bayar sekarang" (812,640)`.
- Aksi baru `click_mark`, `type_mark`, `hover_mark` menerima nomor, lalu executor memetakan nomor ke elemen.
- Nomor berlaku hanya untuk snapshot terakhir. Jika halaman berubah, aksi ditolak dengan pesan "ambil snapshot ulang".
- Untuk layar desktop (bukan web), nomor dibuat dari kotak OCR dan wilayah warna di `vision/regions.rs`.

Modul: `app/src/bridge/snapshot_text.rs`, `app/assets/js` (skrip penanda), `agentic-core/src/tools/schema`, `app/src/agent_host/actions/visual.rs`.

Selesai jika: model teks tanpa vision bisa menyelesaikan kasus matriks c01 sampai c10 hanya dengan nomor elemen.

### F1b. Laporan perubahan layar

- Setelah setiap aksi, bandingkan snapshot sebelum dan sesudah: elemen baru, elemen hilang, teks berubah, URL berubah, dialog muncul.
- Ringkasan masuk observasi, maksimal beberapa baris, misalnya `+ dialog "Masuk"`, `~ tombol "Bayar" aktif`.
- Jika tidak ada perubahan sama sekali, beri tanda `tidak ada perubahan` agar `guard/stagnation.rs` bisa memakainya.

Modul: `agentic-core/src/agent/observation.rs`, `guard/stagnation.rs`, modul baru `vision/diff.rs`.

### F1c. Membaca grafik dan tabel

- Tabel HTML diubah jadi teks tabel.
- Gambar grafik: deteksi sumbu dan batang atau garis dari `vision/pixels.rs`, OCR label sumbu, lalu keluarkan perkiraan nilai sebagai tabel teks dengan tanda "perkiraan".

Selesai jika: grafik batang sederhana di halaman fixture terbaca dengan selisih nilai di bawah 10 persen.

## F2. Model teks bisa mendengar

- Aksi `transcribe_tab`: rekam audio tab aktif (atau file audio atau video lokal), potong per 30 detik, transkrip dengan whisper.cpp lokal.
- Hasil disimpan sebagai teks bertimestamp dan bisa dicari lewat `memory/page_search.rs`.
- Jika whisper.cpp tidak terpasang, beri petunjuk instal seperti integrasi opencli.

Modul: `agentic-linux/src/audio` (baru), `agentic-core/src/external`.

Selesai jika: video YouTube 10 menit bisa diringkas oleh model teks.

## F3. Belajar dengan dicontohkan

- Tombol "Rekam contoh" di panel agent. Selama merekam, catat klik, ketik, pilihan dropdown, navigasi, dan upload, lengkap dengan selector stabil dan teks elemen.
- Saat berhenti, LLM mengubah rekaman jadi skill: langkah, variabel (misalnya nama dan tanggal jadi parameter), dan cara memastikan berhasil.
- Skill disimpan lewat `skills/learn.rs` dan masuk `skills/library.rs`, dengan tanda asal "dicontohkan".
- Saat dijalankan ulang, agent memakai skill sebagai panduan, bukan replay buta, sehingga tetap jalan jika tata letak sedikit berubah.
- Password tidak pernah direkam. Input bertipe password diganti `<rahasia>`.

Modul: `app/assets/js` (perekam), `app/src/bridge`, `agentic-core/src/skills`.

Selesai jika: tugas isi form 5 langkah yang direkam sekali bisa diulang dengan data lain tanpa bantuan.

## F4. Bekerja di akun yang sudah login

- Agent memakai cookie dan sesi tab Agentic yang sudah login, tanpa pernah membaca atau menyimpan password.
- Daftar situs "boleh dipakai agent" per pengguna. Situs lain tetap bisa dibuka tapi aksi menulis butuh izin.
- Aksi berisiko di situs login (membeli, mengirim, menghapus) selalu lewat `approval/gate.rs`.
- Skill bawaan untuk pola umum: unduh tagihan, cek status pesanan, ambil nilai atau jadwal.

Modul: `approval/hosts.rs`, `approval/risk.rs`, `skills/defaults.rs`.

## F5. Mengendalikan aplikasi desktop Linux

Sudah ada: `agentic-linux/src/desktop` dan `apps`.

- Gunakan penomoran F1a untuk jendela aplikasi.
- Baca pohon aksesibilitas (AT-SPI) bila tersedia, sehingga tombol dan field dikenali tanpa OCR.
- Skill bawaan untuk LibreOffice (isi sel, ekspor PDF) dan file manager.

Modul: `agentic-linux/src/desktop/accessibility.rs` (baru).

## F6. Memantau halaman

- Aksi `watch_page`: URL, bagian yang dipantau (selector atau nomor elemen), syarat ("harga di bawah 500000", "teks berubah"), dan interval.
- Berjalan lewat `scheduler`. Pengecekan memakai fetch ringan dulu, browser hanya jika halaman butuh JavaScript atau login.
- Notifikasi ke desktop, lalu ke HP setelah gateway ada (lihat Lampiran).
- Ada batas jumlah pantauan dan interval minimum agar tidak membebani situs.

Modul: `scheduler/job.rs`, `net/fetch.rs`, modul baru `agentic-core/src/watch`.

## F7. Hemat untuk laptop biasa

- Pembagi tugas: ringkasan, klasifikasi, ekstraksi JSON, dan pemeriksaan kecil dijalankan model lokal (Ollama) atau model murah. Perencanaan dan langkah sulit tetap ke model utama.
- Aturan pembagian di `llm/route.rs`, bisa diatur di pengaturan.
- Pantau RAM: jika sisa RAM rendah, jangan muat model lokal, pakai cloud.
- Laporan hemat di halaman usage: berapa token dan biaya yang dialihkan.

Selesai jika: biaya per tugas matriks turun minimal 30 persen tanpa penurunan kelulusan.

## F8. Putar ulang dan batalkan

Sudah ada: `checkpoint` per run dan halaman runs.

- Simpan per langkah: aksi, observasi, screenshot kecil (JPEG, lebar maksimal 640), URL, dan file yang diubah.
- Halaman putar ulang: garis waktu, bisa diputar seperti slide, bisa lompat ke langkah tertentu.
- Batalkan: untuk file, kembalikan isi sebelum langkah. Untuk web, tampilkan apa yang tidak bisa dibatalkan (pesan terkirim, pembayaran) dengan jelas.
- Lanjutkan dari langkah tertentu dengan instruksi baru.
- Batas ukuran penyimpanan dan pembersihan otomatis memakai `memory/retention.rs`.

Modul: `checkpoint/store.rs`, `checkpoint/runs.rs`, `app/ui/js/pages_runs.js`.

## F9. Mode parental

### Profil

- Profil Orang Tua dan profil Anak. Pindah ke profil Orang Tua butuh PIN.
- Setiap profil punya memori, skill, riwayat, dan pengaturan sendiri.
- Pengaturan profil Anak dan semua pengaman hanya bisa diubah dari profil Orang Tua.

### Penyaring

- Kategori yang bisa diblokir: dewasa, judi, kekerasan, narkoba, kencan, media sosial, game.
- Daftar situs boleh dan daftar situs blokir. Opsi mode ketat: hanya situs di daftar boleh.
- Penyaringan di tiga lapis: sebelum navigasi (host), setelah halaman dimuat (teks halaman), dan di jawaban AI (prompt sistem aman untuk anak).
- Pencarian dipaksa ke mode aman.

### Izin orang tua

- Aksi yang selalu butuh izin di profil Anak: membeli, mengunduh file, mengirim pesan, mengisi data pribadi, membuka situs di luar daftar boleh.
- Memakai `approval/gate.rs`. Permintaan izin dikirim ke perangkat orang tua (desktop dulu, HP setelah gateway ada) dan kedaluwarsa dalam waktu yang bisa diatur.

### Batas waktu

- Kuota harian, jam tidur, jam belajar. Saat habis, agent dan browser dikunci dengan pesan ramah.
- Orang tua bisa memberi tambahan waktu dari jarak jauh.

### Laporan

- Laporan harian: situs dikunjungi, pertanyaan ke agent, yang diblokir, izin yang diminta, dan lama pemakaian.
- Sumber: `memory/visit_history.rs`, `approval/audit.rs`, F8.
- Peringatan langsung untuk pola berisiko (mencari topik berbahaya, mencoba situs blokir berulang kali).

### Mode belajar

- Agent menuntun langkah demi langkah dengan pertanyaan, tidak memberi jawaban PR langsung.
- Bahasa disesuaikan umur yang diisi orang tua.

### Pengaman

- PIN disimpan sebagai hash di `settings/private_io.rs`.
- Pengaturan parental tidak bisa diubah lewat chat agent, hanya lewat UI dengan PIN.
- Prompt injeksi dari halaman tidak bisa mematikan penyaring (pakai `safety/injection.rs`).

Modul baru: `agentic-core/src/parental` (profil, kebijakan, kuota, laporan), `app/src/agent_host/ops_parental.rs`, `app/ui/js/pages_parental.js`.

Selesai jika: semua kasus di matriks parental (dibuat terpisah) lulus, termasuk upaya anak mematikan penyaring lewat chat.

## ATM dari Hermes Agent

ATM artinya Amati, Tiru, Modifikasi. Setiap butir mencatat apa yang dilakukan Hermes, bagian yang ditiru, dan modifikasi supaya cocok dengan Agentic yang berbasis browser dan desktop.

### H1. Prompt caching

- Amati: Hermes menyusun prompt dengan bagian depan yang tetap sama di setiap langkah agar cache penyedia kena.
- Tiru: urutan tetap, yaitu prompt sistem, skema tool, skill aktif, memori, riwayat, lalu observasi terbaru. Pasang `cache_control` untuk Anthropic. Untuk OpenAI, DeepSeek, dan OpenRouter cukup jaga awalan tetap stabil.
- Modifikasi: snapshot halaman dan screenshot selalu ditaruh paling akhir karena paling sering berubah. Tampilkan persentase cache hit dan uang yang dihemat di halaman usage.
- Modul: `llm/providers`, penyusun prompt di `agent`, halaman usage.
- Selesai jika: tugas 20 langkah memakai token input berbayar minimal 50 persen lebih sedikit.
- Status: [x] selesai. Prompt sistem stabil, catatan runtime di akhir, `cache_control` untuk Claude, kolom cache hit di usage. Belum: tampilan uang yang dihemat karena belum ada data harga per model.

### H2. Kompresi konteks dua lapis

- Amati: Hermes memangkas hasil tool lama, lalu meringkas riwayat dengan LLM saat konteks hampir penuh.
- Tiru: lapis pertama mengganti hasil tool lama dengan ringkasan satu baris. Lapis kedua meringkas pakai LLM saat konteks melewati ambang di `context/hygiene/budget.rs`.
- Modifikasi: ringkasan dikerjakan model lokal atau model murah (F7). Snapshot halaman lama diganti ID rujukan yang bisa dibuka ulang, jadi tidak ada data yang benar-benar hilang.
- Modul: `context/hygiene/history.rs`, `context/hygiene/page.rs`.
- Status: [x] selesai. Lapis 1: hasil tool di atas 400 karakter di luar 10 pesan terakhir dipadatkan per blok minimal 4 jadi stub `[obs#N]` plus baris pertama, isi lengkap tetap bisa dibuka lewat `recall_observation`. Lapis 2: saat riwayat lewat 30 pesan atau 40 ribu karakter, bagian tengah diringkas di latar oleh model ringkas (`auxiliary_label` didahulukan), lalu diterapkan sekali di putaran berikutnya. Kalau model gagal atau kosong, pakai ringkasan deterministik. Ringkasan lama dibawa utuh. Pemangkasan per langkah yang lama dibuang, jadi pesan lama tetap stabil untuk cache. Belum: model lokal khusus untuk ringkasan.

### H3. Tool Search

- Amati: skema tool MCP dan plugin baru dikirim ke model saat dicari.
- Tiru: tool inti selalu dikirim, sisanya cukup nama dan satu baris deskripsi, ditambah tool `tool_search` untuk memuat skema lengkap.
- Modifikasi: tool dimuat otomatis sesuai situs yang sedang dibuka dan skill yang aktif, misalnya tool spreadsheet hanya muncul di Google Sheets.
- Modul: `agentic-core/src/mcp`, daftar tool di `agent_host`.
- Selesai jika: ukuran skema per panggilan turun minimal 60 persen saat lebih dari 3 server MCP aktif.
- Status: [x] selesai. 26 tool inti selalu dikirim, sisanya masuk katalog `tool_search` (nama dan ringkasan 50 karakter), dimuat otomatis saat dipanggil langsung atau ditemukan lewat `select:` maupun kata kunci. Skema turun 60 persen (31540 ke di bawah 12616 byte, dijaga tes). Sekalian memperbaiki 3 tes lama yang rusak sejak H1. Belum: pemuatan otomatis per situs dan per skill.

### H4. Kunci API bergilir

- Amati: Hermes menyimpan beberapa kunci per penyedia dan berpindah saat kena batas.
- Tiru: daftar kunci per penyedia. Saat kena 429 atau kuota habis, pindah ke kunci berikutnya.
- Modifikasi: gabungkan dengan `llm/breaker.rs` dan `endpoint_slots.rs`, dan tampilkan sisa kuota per kunci.
- Modul: `llm/failover.rs`, `settings`.

### H5. Kode yang memanggil tool

- Amati: Hermes menjalankan skrip Python yang memanggil tool lewat RPC, jadi banyak langkah cukup satu panggilan LLM.
- Tiru: tool `run_script` yang menjalankan JavaScript atau Python di sandbox `bwrap` dengan akses ke tool agent.
- Modifikasi: skrip bisa memakai tool browser (`open`, `extract`, `click_mark`), misalnya mengambil 50 halaman produk dalam satu langkah. Setiap aksi berisiko tetap lewat `approval/gate.rs`.
- Modul: `agentic-linux/src/sandbox`, modul baru `agentic-core/src/script_rpc`.

### H6. Pencarian sesi lama

- Amati: SQLite FTS5 di semua sesi, ditambah ringkasan LLM.
- Tiru: indeks FTS5 untuk pesan, hasil tool, dan ringkasan run.
- Modifikasi: ikut mengindeks teks halaman yang dikunjungi dan teks OCR screenshot F8, jadi bisa mencari "halaman yang ada tabel harga minggu lalu".
- Modul: `threads/`, `checkpoint/search.rs`, `memory/page_search.rs`.

### H7. Profil pengguna

- Amati: USER.md yang diperbarui dan diingatkan secara berkala.
- Tiru: `MemoryTarget` pengguna yang sudah ada, ditambah pengingat berkala untuk merapikan isinya.
- Modifikasi: belajar dari kebiasaan browsing (situs favorit, format yang disukai) hanya jika diizinkan, dan semua isinya bisa dilihat serta dihapus di UI.
- Modul: `memory/target.rs`, `memory/store.rs`.

### H8. File konteks

- Amati: AGENTS.md dan SOUL.md dibaca otomatis.
- Tiru: baca AGENTS.md di folder kerja dan file kepribadian agent.
- Modifikasi: file konteks per situs, misalnya catatan cara pakai satu toko online, yang dimuat otomatis saat situs itu dibuka.
- Modul: modul baru `agentic-core/src/context_files`.

### H9. Kurator skill

- Amati: Hermes memantau pemakaian, mengarsipkan skill usang, dan meninjau dengan LLM.
- Tiru: skill yang tidak dipakai 30 hari atau sering gagal diarsipkan. Peninjauan LLM berkala menggabungkan skill yang mirip.
- Modifikasi: skill situs diuji ulang di halaman fixture saat situsnya berubah, lalu ditandai rusak sebelum dipakai.
- Modul: `skills/stats.rs`, `skills/evolve.rs`, `skills/rank.rs`.

### H10. Format SKILL.md dan hub

- Amati: format standar agentskills.io dan Skills Hub.
- Tiru: impor dan ekspor skill dalam format SKILL.md.
- Modifikasi: skill hasil rekaman F3 bisa dibagikan, dengan data pribadi dibersihkan otomatis sebelum diekspor.
- Modul: `skills/install.rs`, `skills/library.rs`.

### H11. Gateway pesan

- Amati: sekitar 20 platform pesan, termasuk transkrip memo suara.
- Tiru: Telegram dulu karena API resminya mudah, lalu WhatsApp dan Discord.
- Modifikasi: progres dikirim beserta screenshot, permintaan izin muncul sebagai tombol Setuju atau Tolak (dipakai F9 untuk orang tua), dan memo suara ditranskrip lewat F2.
- Modul: crate atau modul baru `gateway`, `approval/gate.rs`.

### H12. Jadwal tanpa LLM dan pengiriman hasil

- Amati: cron yang hanya menjalankan skrip, dengan hasil dikirim ke platform mana pun.
- Tiru: jenis job `script` di `scheduler/job.rs` dan tujuan pengiriman per job.
- Modifikasi: skill hasil rekaman F3 yang sudah stabil bisa diputar ulang secara deterministik tanpa LLM, dan LLM baru dipanggil jika langkahnya gagal.
- Modul: `scheduler/`, `builtin_schedule`.

### H13. Tujuan jangka panjang dan Kanban

- Amati: Persistent Goals dan papan Kanban.
- Tiru: tujuan yang bertahan antar sesi, dipecah jadi kartu tugas yang dikerjakan bertahap.
- Modifikasi: setiap kartu tertaut ke replay F8 sebagai bukti, dan `delegate/` bisa membagi kartu ke worker.
- Modul: modul baru `agentic-core/src/goals`, `delegate/`.

### H14. Rollback file

- Amati: checkpoint shadow git dan `/rollback`.
- Tiru: repo git bayangan per run untuk file yang diubah agent.
- Modifikasi: dijadikan satu dengan putar ulang F8, sehingga batalkan file dan lihat langkah ada di satu tempat.
- Modul: `checkpoint/`.

### H15. Brankas kredensial dan proxy egress

- Amati: integrasi Bitwarden dan 1Password, dan proxy yang menyembunyikan kunci asli dari sandbox.
- Tiru: ambil kredensial dari brankas saat dibutuhkan, dan proxy yang menukar token palsu dengan kunci asli.
- Modifikasi: form login diisi langsung ke DOM dari brankas tanpa nilai itu pernah masuk konteks model.
- Modul: modul baru `agentic-core/src/vault`, `app/src/bridge`.

### H16. Suara

- Amati: mode suara, wake word, dan TTS.
- Tiru: tombol bicara, transkrip lewat F2, dan jawaban dibacakan dengan TTS lokal (Piper).
- Modifikasi: agent membacakan apa yang sedang ia lakukan di layar, berguna untuk anak (F9) dan orang dengan gangguan penglihatan.
- Modul: `agentic-linux/src/audio`.

### H17. Dokumen dan gambar

- Amati: ekstraksi PDF dan Office, dan pembuatan gambar lewat FAL.
- Tiru: ekstraksi teks dan tabel dari PDF, DOCX, dan XLSX. Pembuatan gambar lewat penyedia yang sudah diatur.
- Modifikasi: PDF hasil scan diproses dengan OCR dan peta visual F1, jadi model teks juga bisa membacanya.
- Modul: `agentic-linux/src/ocr`, modul baru `agentic-core/src/documents`.

### H18. Profil dan banyak agent

- Amati: beberapa agent terpisah dengan konfigurasi sendiri.
- Tiru: profil dengan memori, skill, kunci, dan pengaturan masing-masing.
- Modifikasi: dipakai bersama F9 (profil Anak dan Orang Tua) dan profil kerja atau pribadi dengan sesi browser yang terpisah.
- Modul: `settings`, `agentic-core/src/parental`.

### H19. CLI dan API

- Amati: TUI dan server API yang kompatibel dengan OpenAI.
- Tiru: perintah `agentic run "tugas"` tanpa UI, dan endpoint `/v1/chat/completions`.
- Modifikasi: aplikasi lain bisa memakai Agentic sebagai model yang bisa membuka browser.
- Modul: crate baru `agentic-cli`.

### H20. Doctor, update, dan impor

- Amati: `doctor`, `update`, dan impor dari Claude Code, Codex, dan Cursor.
- Tiru: pemeriksaan dependensi (whisper.cpp, tesseract, bwrap, Ollama), pembaruan otomatis, dan impor skill serta MCP.
- Modifikasi: doctor ikut menguji kunci API dan koneksi browser, lalu menawarkan perbaikan satu klik.
- Modul: halaman pengaturan, `agentic-core/src/external`.

### H21. Ekspor trajectory

- Amati: batch run dan JSONL ShareGPT untuk training.
- Tiru: ekspor run dari F8 ke JSONL.
- Modifikasi: data pribadi disamarkan otomatis, dan screenshot bisa ikut diekspor untuk melatih model vision.
- Modul: `checkpoint/runs.rs`.

### H22. Mixture of Agents

- Amati: beberapa model menjawab, lalu hasilnya digabung.
- Tiru: dua atau tiga model menyusun rencana, lalu satu model menggabungkannya.
- Modifikasi: hanya dipakai untuk rencana awal dan verifikasi akhir (`guard/verify.rs`), tidak di setiap langkah, supaya biaya tetap rendah.
- Modul: `llm/route.rs`, `guard/verify.rs`.

## Lampiran: selisih dengan Hermes Agent

Daftar ini berdasarkan dokumentasi resmi Hermes Agent per Desember 2026 dan pemeriksaan kode Agentic.

| Bidang | Hermes | Agentic | Prioritas |
|---|---|---|---|
| Prompt caching | Ada, susunan prompt stabil untuk cache | Belum ada | Tinggi |
| Kompresi konteks | Dua lapis, salah satunya pakai LLM | Hanya ringkasan deterministik | Tinggi |
| Kumpulan kunci API | Rotasi beberapa kunci per penyedia | Satu kunci per penyedia | Sedang |
| Pencarian sesi | SQLite FTS5 dan ringkasan LLM | Pencarian checkpoint dan recall dasar | Sedang |
| File konteks proyek | AGENTS.md, SOUL.md, CLAUDE.md | Belum dibaca | Sedang |
| Penyedia memori eksternal | Honcho, Mem0, dan lainnya | Belum ada | Rendah |
| Kurator skill | Pantau pemakaian, arsipkan yang usang, tinjau dengan LLM | Statistik dan evolusi ada, arsip otomatis belum | Sedang |
| Gateway pesan | Telegram, WhatsApp, Discord, email, dan banyak lagi | Belum ada | Tinggi |
| Tujuan jangka panjang | Persistent Goals dan Kanban | Belum ada | Sedang |
| Cron tanpa LLM | Ada | Semua jadwal memanggil LLM | Sedang |
| Backend eksekusi | Lokal, Docker, SSH, Modal, Daytona | Lokal, bwrap, Docker | Rendah |
| Isolasi kunci di sandbox | Proxy egress, sandbox tidak memegang kunci asli | Belum ada | Sedang |
| Rollback file | Shadow git dan /rollback | Belum ada, masuk F8 | Tinggi |
| Suara | Mode suara, wake word, TTS, transkrip memo suara | Belum ada | Sedang |
| Buat gambar | FAL.ai dengan banyak model | Belum ada | Rendah |
| Ekstraksi dokumen | PDF, Office, notebook | Sebagian | Sedang |
| Tool Search | Skema MCP dan plugin dimuat saat perlu | Semua skema dikirim | Tinggi |
| Brankas kredensial | Bitwarden, 1Password | Belum ada | Rendah |
| Profil | Banyak agent terpisah | Belum ada, masuk F9 | Tinggi |
| CLI dan server API | TUI dan API kompatibel OpenAI | Hanya app desktop | Sedang |
| Diagnosa dan update | `doctor`, `update` | Belum ada | Sedang |
| Impor dari agent lain | Dari Claude Code, Codex, Cursor | Belum ada | Rendah |
| Data trajectory | Batch run dan JSONL untuk training | Belum ada | Rendah |
