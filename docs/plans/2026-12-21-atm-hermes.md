# Plan ATM dan Hermes ke Agentic AISemut

## Arah

Plan ini menggantikan plan 2026-12-18. Isinya hasil riset tiga hal: fitur peliharaan, kode Hermes Agent di `~/.hermes/hermes-agent`, dan audit Agentic sendiri. H1, H2, dan H3 dari plan lama sudah selesai (commit 8bccbc0, fe13f78, f6f0de6), jadi tidak diulang di sini.

Cara kerja:
- Satu item dikerjakan satu subagent, lalu diperiksa dan di-commit sebelum lanjut ke item berikutnya.
- Item yang tidak menyentuh file yang sama boleh jalan paralel.
- Setiap item yang selesai diberi baris `- Status: [x] selesai. ...` tepat di bawah judulnya.
- Aturan proyek tetap berlaku: tanpa komentar, setiap file kode di bawah 200 baris, konstanta bernama, tes untuk jalur penting.

Kode item: `A` perbaikan Agentic, `R` tiruan Hermes, `M` fitur peliharaan, `L` sisa plan lama.

## Urutan

| Fase | Isi | Alasan |
|---|---|---|
| 0 | A1 sampai A6 | Rusak atau berisiko, harus beres dulu |
| 1 | R1 sampai R7 | Murah dan nilainya tinggi untuk mutu agent |
| 2 | A7 sampai A14 | Kerapian dan ketahanan |
| 3 | M1 sampai M6 | Fitur yang terlihat pengguna dari peliharaan |
| 4 | R8 sampai R24 | Tiruan Hermes lanjutan |
| 5 | M7 sampai M10, L | Fitur besar dan sisa plan lama |

## Fase 0. Perbaikan yang rusak atau berisiko

### A1. Model bawaan bukan IP pribadi
- Status: [x] selesai. URL bawaan kosong, `configured_models` di `llm/resolve.rs` menghentikan setup dengan pesan "Model belum diatur", ditambah tes di `settings_request.rs`. Setup masih hanya jalan saat app dibuka, jadi A2 perlu memicu setup ulang setelah simpan.
`settings/agent_settings.rs:8-9` memakai `http://100.90.80.90:8090/v1` (Tailscale) sebagai URL bawaan, dan `tests/settings_store.rs:50` menguncinya. Instalasi baru langsung menunjuk host yang tidak bisa dijangkau orang lain. Ganti bawaan jadi kosong. Saat model belum diatur, tampilkan ajakan "atur model dulu" alih-alih galat koneksi.

### A2. Halaman Settings
- Status: [x] selesai. Halaman Pengaturan (`pages_settings.js`, `ops_pages_settings.rs`, `settings/form.rs`) dengan tes koneksi, kunci tetap di `secrets.json`, setup diulang setelah simpan lewat `agent_host/setup.rs`. Belum dicoba klik di UI.
Belum ada UI untuk model, kunci API, mode sandbox, auto-allow, dan embeddings. Pengguna harus menyunting `settings.json` dan `secrets.json` sendiri, padahal pesan di `sandbox/mode.rs:8,49` dan `agent/builtin_run.rs:15` menyuruh "buka Settings". Buat halaman Settings dengan tombol "tes koneksi". Kunci API disimpan lewat M7 bila sudah ada, sementara itu tetap di `secrets.json`.

### A3. `open_app` hanya dari folder aplikasi
- Status: [x] selesai. `apps/trusted.rs` meng-canonicalize path dan menolak `.desktop` di luar `application_dirs()`, ditambah 8 tes di `tests/apps_trusted_path.rs`.
`apps/index.rs:34-37` dan `apps/open.rs:8` menerima path `.desktop` absolut mana saja. File yang ditulis agent sendiri bisa menjalankan baris Exec apa pun, dan `agent_auto_allow` melewati izin (`approval/gate.rs:51`). Batasi ke file di dalam `application_dirs()`.

### A4. Artefak HTML disandbox ketat
- Status: [x] selesai. Kedua iframe tanpa `allow-same-origin`, `agentic-artifact://` mengirim `ARTIFACT_CSP` dengan `connect-src 'none'`, dan `tauri.conf.json` punya CSP nyata. `'unsafe-eval'` masih perlu untuk `eval_js`. Artefak yang memakai localStorage atau fetch same-origin kini gagal, belum dicoba manual di UI.
`app/ui/js/output_canvas.js:24` dan `app/ui/agent.html:116` memberi iframe `allow-scripts allow-same-origin`, dan `tauri.conf.json:13` memasang `csp: null`. HTML buatan model bisa mengirim data ke URL mana pun. Buang `allow-same-origin` dan sajikan artefak dengan CSP `connect-src 'none'` dari `app/src/artifacts.rs`.

### A5. `view_image` butuh izin
- Status: [x] selesai. `FileTools::resolve_image` meng-canonicalize path, gambar di workspace, artefak, dan Pictures (`XDG_PICTURES_DIR`) langsung jalan, lokasi lain lewat izin `files.view_image` di `agent/image_consent.rs`. Ditambah 6 tes di `tests/files_image_access.rs`.
`agent_host/actions/image.rs:18` membaca gambar apa pun di `$HOME` tanpa izin, lalu mengirimnya ke model. Batasi ke workspace dan Pictures, dan minta izin untuk lokasi lain.

### A6. Mode parental yang dijanjikan belum ada
- Status: [x] selesai. Dicek dengan grep di `app`, `crates`, dan prompt: tidak ada teks UI atau prompt yang mengaku ada mode parental, screen time, blocklist, atau safe search. Tidak perlu ubah kode, fiturnya tetap di L-F9.
Kata parental, screen time, blocklist, dan safe search tidak ditemukan di kode. Ini fitur baru, bukan perbaikan. Untuk sekarang, pastikan tidak ada teks UI atau prompt yang mengaku fitur ini sudah ada. Pengerjaannya ada di L-F9.

## Fase 1. Hermes, murah dan bernilai tinggi

### R1. Pagar loop tool
- Status: [x] selesai. `guard/tool_loop/` menggantikan `stagnation.rs`: panggilan sama gagal warn 2 / blok 5, tool sama gagal warn 3 / stop 8, tanpa kemajuan warn 2 / blok 5, dengan hasil sintetis berisi saran. Blok dan stop hanya untuk run tanpa pengawasan (`RunOrigin::Scheduled`), run interaktif hanya diberi peringatan. Belum dicoba di aplikasi.
Tiruan `agent/tool_guardrails.py`. Panggilan sama yang gagal: peringatan di kali ke-2, blokir di kali ke-5. Tool sama yang gagal: peringatan di kali ke-3, berhenti di kali ke-8. Tanpa kemajuan: peringatan di kali ke-2, blokir di kali ke-5. Yang dikembalikan hasil tool sintetis berisi saran pemulihan, bukan galat. Blokir keras hanya saat jalan tanpa pengguna (jadwal atau gateway). Saat interaktif cukup peringatan. Menggantikan `guard/stagnation.rs` yang hanya mengecek aksi persis sama.

### R2. Spillover hasil tool besar
- Status: [x] selesai. `context/spillover.rs` menyimpan hasil tool di atas 16 ribu karakter (atau lewat anggaran 48 ribu per putaran) ke `<runs_dir>/spillover/{hash}.txt`, masuk `ObservationStore`, dan model hanya menerima cuplikan 4 ribu karakter (40 persen awal, 60 persen akhir) plus path dan id obs. Nama file dari hash isi, jadi byte-stabil. Belum: pembersihan file lama, recall penuh di atas 6000 karakter, uji di aplikasi.
Tiruan `tools/tool_result_storage.py` dan `tools/tool_output_truncate.py`. Hasil di atas ambang disimpan ke `cache/spillover/{id}.txt`, lalu yang dikirim ke model hanya cuplikan plus path, dalam batas anggaran per putaran. Potongan menyimpan 40 persen awal dan 60 persen akhir dengan satu penanda di tengah. Dipadukan dengan `ObservationStore` dari H2 supaya tetap bisa di-recall.

### R3. Pembuangan gambar yang ramah cache
- Status: [x] selesai. `context/hygiene/image_eviction.rs` membuang gambar terlama per batch 8 hanya saat lewat 20 gambar atau 24 MB, minimal 3 disisakan, stub tetap byte-stabil. Belum dicoba di run sungguhan.
`context/hygiene/visual.rs` (`prune_visual_context`) menyimpan N gambar terbaru, jadi jendelanya bergeser setiap putaran dan cache prompt meleset. Tiru `agent/image_eviction_policy.py`: gambar baru dibuang hanya saat permintaan akan lewat 20 gambar atau 24 MB, dibuang per batch 8, dan minimal 3 gambar disisakan.

### R4. Penjaga balasan kosong dan berulang
- Status: [x] selesai. `guard/empty_reply.rs` mencoba ulang model yang sama sekali, lalu pindah ke model cadangan pada balasan kosong kedua (langsung di balasan pertama bila input di atas 32 ribu token), dihitung lewat `RetryBudget`; berhenti jelas bila cadangan atau anggaran habis. `guard/repetition.rs` (port repetition_guard Hermes) memotong pengulangan jendela 60 karakter sebelum balasan disimpan. Belum diuji dengan LLM sungguhan.
Tiruan `agent/empty_response_guard.py` dan `agent/repetition_guard.py`. Dua balasan kosong berturut-turut langsung pindah ke model cadangan, dengan anggaran retry yang memperhatikan biaya. Pengulangan 60 karakter atau lebih dipotong sebelum lanjutan karena batas panjang.

### R5. Tinjauan latar untuk memori dan skill
- Status: [x] selesai. `agent/background_review.rs` setiap 10 putaran mengirim pesan yang sama plus instruksi tinjauan lewat model ringkas di latar, lalu `review_apply.rs` menyimpan memori dan memicu `learn_skill`/`evolve_skill` otomatis; galat hanya dicatat. Belum dicoba dengan model sungguhan; cache prefix belum terbukti kena.
Tiruan `agent/background_review.py`. Setiap 10 putaran, agent di-fork di latar memakai prefix cache yang sama, hanya dengan tool memori dan skill, lalu ditanya apakah ada yang perlu disimpan. Ini yang membuat `skills/learn.rs` dan `skills/evolve.rs` akhirnya terpicu otomatis. Dijalankan memakai model ringkas.

### R6. Batch tool paralel
- Status: [x] selesai. `tools/batch_plan.rs` membagi antrean jadi segmen paralel/berurutan seperti Hermes (alat baca saja dengan path jelas dan tidak tumpang tindih), lalu `agent/parallel_reads.rs` menjalankan `read_file`/`list_dir`/`search_files` bersamaan dengan `thread::scope` (maks 8) dan menerapkan hasil sesuai urutan asli lewat guard yang sama. Alat lain tetap berurutan karena executor butuh `&mut self`. Percepatan nyata belum diukur.
Tiruan `_should_parallelize_tool_batch` di `agent/tool_dispatch_helpers.py`. Batch dijalankan paralel hanya kalau semuanya tool baca saja, path-nya sudah dinormalkan dan tidak bertumpuk. Tool dengan cakupan tidak jelas menjadi pembatas. `tool_queue` sekarang selalu berurutan, padahal `read_only.rs` sudah tahu tool mana yang aman.

### R7. Pencarian sesi yang jujur dan cepat
- Status: [x] selesai. `checkpoint/sessions/` memakai indeks SQLite FTS5 (rusqlite bundled) di `runs_dir/session-index.sqlite3` yang diperbarui per file (mtime dan ukuran), satu hasil per garis keturunan sesi, dengan empat mode: cari, gulir sekitar pesan, baca, jelajah. Teks skema tidak lagi bohong. Belum dicoba di aplikasi.
`checkpoint/search.rs` hanya memindai JSON run dengan contains-all, padahal skemanya mengaku "SQLite FTS5". Tiru `tools/session_search_tool.py`: indeks FTS5 dideduplikasi per garis keturunan sesi, dengan empat mode (cari, gulir sekitar pesan, baca, jelajah) dan tanpa panggilan LLM. Sebelum indeks siap, betulkan dulu teks skemanya.

## Fase 2. Kerapian dan ketahanan Agentic

### A7. Galat simpan tidak ditelan
- Status: [x] selesai. Tujuh titik simpan (audit, checkpoint run, ledger skill, statistik pemakaian, pustaka harness, memori, episode) kini mencatat galat lewat `log_ai_error` dengan konstanta tahap bernama; `diagnostics::path_error` merapikan pesan. Tes `tests/save_failures.rs` memaksa ketujuhnya gagal dan memastikan semua tercatat di log AI.
Ada 64 `let _ =`. Yang berbahaya: `approval/audit.rs:43-47` (audit gagal diam-diam), `agent/run_file.rs:34` (checkpoint, resume bisa gagal tanpa jejak), `skills/ledger.rs:104-107`, `usage/stats.rs:87-90`, `harness/library.rs:24-27`, `agent/builtin_memory.rs:22,30`, dan `builtin_run.rs:61`. Kembalikan `Result` atau catat lewat `diagnostics::log_ai_error`.

### A8. Panggilan blocking di jalur async
- Status: [x] selesai. Clipboard (`agentic-linux/desktop/clipboard.rs`) memakai `tokio::process` dengan batas waktu 2 detik dan membunuh proses yang macet; bila baca clipboard macet, paste tetap jalan tanpa memulihkan isi lama. `ticker` menjalankan `tick` di `spawn_blocking`. `ExternalRunner` memakai `spawn_blocking` di runtime tokio dan jatuh ke thread biasa di luar runtime. Ada tes untuk clipboard dan opencli yang macet.
`desktop/input.rs:43,46,52` memanggil `xclip` sinkron di dalam `async fn paste_text`, dan `xclip -o` bisa macet. `ticker.rs:33` menjalankan `runtime.tick` (IO sinkron di bawah std Mutex) di runtime tokio. `external/runner.rs:45,64` membuat thread baru tanpa batas di setiap panggilan. Pakai `spawn_blocking` atau `tokio::process::Command` dengan timeout.

### A9. Satu bahasa untuk teks
- Status: [x] selesai. Semua prompt dan skill di `assets/` serta teks yang dikirim ke model di `src/` kini berbahasa Inggris. Teks UI tetap Indonesia dan dipindah ke konstanta di modul baru `ui_text` (`agent_logs`, `agent_status`, `app_actions`, `app_labels`, `app_status`, `labels`, `tool_logs`) dengan helper `render` untuk placeholder. Tes ikut diperbarui; 671 tes lolos.
Sekitar 30 tempat mencampur Indonesia dan Inggris, misalnya `code/report.rs:21`, `agent/code_events.rs:15`, `builtin_mcp.rs:89`, `builtin_skill_learning.rs:92`, `builtin_memory.rs:40`, `handoff_trigger.rs:14`, dan `builtin_skills.rs:23`. Teks untuk model dibuat Inggris, teks UI dikumpulkan di satu modul supaya siap untuk M10.

### A10. Tes untuk modul inti
- Status: [x] selesai. Tes baru untuk checkpoint store, urutan threads store, dan ranking tool_search; resume sudah dicakup tests/agent_checkpoint.rs.
Belum ada tes untuk checkpoint, threads, tools/schema (urutan skor `tool_search`), tabs, ai_tab, dan code/report. Prioritas: checkpoint round-trip dan resume, urutan thread store, dan peringkat `tool_search`.

### A11. Batas tidak diduplikasi
- Status: [x] selesai. Batas skema opencli, execute_rust dan find_files diambil dari konstanta; tes per skema.
Batas timeout opencli di `external/opencli.rs:12-13` diulang sebagai angka di `tools/schema/integrations.rs:12`, begitu juga `schema/code.rs:31` dan `schema/files.rs:64`. Bangun skemanya dari konstanta lewat `json!`.

### A12. Clippy dan file yang hampir 200 baris
- Status: [x] selesai. Clippy core 28 jadi 23 peringatan; tests/agent_completion.rs dipecah; app/src/selftest/interaction_cases.rs dipecah ke interaction_effects.rs (95 dan 110 baris).
Bereskan 3 peringatan clippy: `memory/retention.rs:57` (`&PathBuf` jadi `&Path`), dan `threads/store.rs:74` serta `tools/schema/tool_search.rs:110` (`sort_by_key(Reverse(..))`). Pecah dulu `selftest/interaction_cases.rs` (197 baris) dan `tests/agent_completion.rs` (196 baris) sebelum disentuh lagi.

### A13. Gagal start tanpa panik
- Status: [x] selesai. Bila tauri gagal start, modul baru `app/src/startup_failure.rs` mencatat error lewat `log_ai_error` dan stderr, menampilkan dialog error GTK (tanpa dependensi baru, dilewati bila tidak ada display), lalu keluar dengan kode 1. Dialog belum dicoba langsung di app.
`app/src/lib.rs:51` panik saat gagal jalan. Ganti dengan dialog galat lalu keluar dengan rapi.

### A14. Jam lokal untuk jadwal
- Status: [x] selesai. Jam lokal (local_clock) dipasang di app untuk scheduler; FixedOffsetClock untuk tes; tes jadwal harian +7 jam.
`scheduler/clock.rs:6-8` memakai offset UTC 0 sebagai bawaan. Pastikan app selalu memasang `local_clock`, dan tambahkan tes supaya jadwal harian tidak jalan di jam UTC.

## Fase 3. Peliharaan, yang terlihat pengguna

### M1. Mesin status peliharaan
- Status: [x] selesai. Modul pet (state, tick, aksi, mood, tahap, hadiah harian, persistensi aman) plus utilitas catch_up umum; 25 tes.
Port modul peliharaan, Rust murni:
- Stat: kenyang, energi, senang, ikatan, serta XP dan level (100 XP per level).
- Tick 600 detik. Kejar-ketinggalan saat offline dibatasi 8 jam, dan sisa detiknya dibawa ke tick berikutnya.
- Tidur mengisi energi dan bangun sendiri di 100. Saat tidur hanya bangun, hadiah harian, dan fokus yang diterima.
- Cooldown: beri makan 10 detik, main 30 detik, elus 5 detik, latih 60 detik.
- Tahap evolusi Baby, Rookie, Champion, plus hadiah harian sekali sehari.
- Mood dipilih dengan urutan tetap: tidur, lelah, marah, sedih, gugup, sayang, senyum, diam.
- JSON yang rusak jatuh ke status aman.

Pola kejar-ketinggalan yang dibatasi dijadikan utilitas umum supaya bisa dipakai scheduler dan rekap usage.

### M2. Log agent jadi gelembung status
- Status: [x] selesai. Modul pet::bubble memetakan baris log agent ke gelembung berekspresi (awalan, frasa khusus, buang baris berisik, potong 220 karakter); 8 tes.
Tiruan `format_agent_bubble`. Awalan log dipetakan ke ekspresi: ✓ lompat, ❓ kaget, ✕ gugup, ▶ kedip, 💬 senyum, ⏸ lelah, menjalankan helper menjadi coding, dan tanpa model menjadi sedih. Baris berisik dibuang, dan gelembung dipotong di 220 karakter. Berguna sebagai tampilan status tenang walaupun tanpa peliharaan.

### M3. Jendela peliharaan
- Status: [x] selesai. Jendela pet transparan dan bisa diseret (app/src/pet, app/ui/pet) dengan 20 Lottie dan 3 suara, posisi rumah ternormalisasi, mode ukuran, berkeliaran, dipulihkan saat buka, jeda saat tersembunyi; log agent menggerakkan gelembung. Belum dicek visual.
Jendela mengambang yang bisa diseret, dengan 20 ekspresi Lottie dan suara. HTML dan JS-nya berasal dari satu sumber. Posisi rumah disimpan dalam koordinat ternormalisasi, ada mode ukuran, berkeliaran di dekat rumah, dan dipulihkan saat app dibuka. Animasi dan suara berhenti saat jendela tersembunyi (`visibilitychange`).

### M4. Mode fokus dan satu predikat tenang
- Status: [x] selesai. `should_interrupt` di core, dipakai gelembung agent dan pengingat perawatan. Fokus 25 menit.
`focus_start` memasang `focus_until` 25 menit. Satu fungsi `should_interrupt()` menjawab apakah tab tersembunyi, peliharaan tidur, mode fokus aktif, atau agent sedang coding. Semua notifikasi, toast, dan sapaan memeriksa fungsi ini.

### M5. Pengingat perawatan
- Status: [x] selesai. `care_need` di core (lapar ≤ 30, main ≤ 35), dikirim ke JS sebagai `careNeed`.
Tiruan `careNeed` dan `maybeRequestCare`. Minta perawatan secara berkala, tetapi tidak saat pengguna sedang menyeret, panel atau gelembung terbuka, tab tersembunyi, atau `should_interrupt()` bilang jangan.

### M6. Tanya cepat dari peliharaan
- Status: [x] selesai. Chip dan input tanya cepat di panel, perintah pet_ask meneruskan ke agentChat tanpa membuka jendela utama.
Kolom input dan chip di panel peliharaan untuk mengirim perintah tanpa membuka UI utama.

## Fase 4. Hermes lanjutan

### R8. Penjaga status file antar-agent
- Status: [x] selesai. FileStateGuard per path (Arc<Mutex>), write/patch/read diberi id agent, tulis ditolak bila agent lain menulis setelah read terakhir; 7 test.
Tiruan `tools/file_state.py`. Cap baca per agent dan kunci per path, supaya subagent tidak menimpa tulisan yang lebih baru.

### R9. Persetujuan pintar
- Status: [x] selesai. `approval/smart.rs` + `AgentRuntime::with_smart_approval`; hanya vonis low-risk eksplisit yang melewati prompt. Opt-in, belum dipakai app. Disambung: setelan `agent_smart_approval` (bawaan mati) dan toggle "Persetujuan pintar" di Pengaturan, juri `approval/model_judge.rs` memakai model bantu dengan batas 30 detik, host sensitif dan risiko External tidak pernah lewat juri.
Tiruan `tools/approval_smart.py`. Model murah menilai risiko perintah. Komentar shell dibuang dulu, perintah dibungkus XML, dan instruksi di dalamnya diabaikan. Saat ragu, tetap minta izin pengguna.

### R10. Cek malware OSV
- Status: [x] selesai. `mcp/osv_guard.rs` di `StdioPool::with_osv_guard`; blok hanya MAL-*, timeout 300 ms, cache disk, fail-open. Opt-in, belum dipakai app. Disambung: `mcp_runner` memasang `with_osv_guard` lewat `HttpOsvPort` bila `agent_mcp_osv_check` aktif (bawaan nyala), server yang diblokir dicatat di panel.
Tiruan `tools/osv_check.py`. Cek advisory MAL-* sebelum server MCP npx atau uvx dijalankan. Sekitar 300 ms, cache di disk, dan tetap lanjut kalau layanan tidak bisa dijangkau.

### R11. Cache hasil web
- Status: [x] selesai. `net/search_cache.rs` (TTL 20 menit, bucket limit, single-flight) dan `net/extract_cache.rs` (TTL 1 jam). Opt-in lewat `cached_research`. Disambung: `web_search` dan `web_extract` di app lewat `WebCaches` (dipegang `AppState`), cache dipakai setelah cek keamanan, URL yang memuat placeholder vault tidak di-cache.
Tiruan `tools/web_result_cache.py`. TTL 20 menit, satu panggilan untuk pencarian identik yang sedang berjalan, batas dibulatkan ke 10, 20, 50, atau 100, dan cache ekstrak di disk. Cache hanya dipakai setelah cek keamanan lolos.

### R12. Pertanyaan sampingan
- Status: [x] selesai. `AgentRuntime::ask_side_question`, fork tanpa tool, riwayat utama tidak berubah. Belum ada parsing /btw di app. Disambung: pesan berawalan `/btw` dijawab lewat `ask_side_question` tanpa mengubah run, jawaban dipoll ticker (`side_questions.rs`) dan tampil sebagai baris 💡. `PageAwareLlm` kini meneruskan `ask_side`.
Tiruan `agent/side_question.py`. Dijawab lewat fork dengan cache yang sama dan tanpa tool, jadi riwayat utama tidak berubah.

### R13. Petunjuk subfolder
- Status: [x] selesai. `files/subdir_hints.rs`; AGENTS.md ditempel ke hasil tool sekali per folder, di dalam jail, symlink ditolak.
Tiruan `agent/subdirectory_hints.py`. Saat tool menyentuh folder yang punya `AGENTS.md`, isinya ditempel ke hasil tool, bukan ke prompt sistem, supaya cache tetap kena.

### R14. Tool klarifikasi dan todo bernomor revisi
- Status: [x] selesai. Modul clarify dan todo plus reinject setelah kompresi; belum di-wire ke app. Disambung: tool `todo` memakai `TodoStore` bernomor revisi (`builtin_todo.rs`) dan disuntik ulang setelah kompresi riwayat; jawaban `ask_user` berpilihan dikirim sebagai hasil clarify terstruktur. UI baru: Todo kini disimpan per thread.
Tiruan `tools/clarify_tool.py` dan `tools/todo_tool.py`. Pertanyaan pilihan ganda terstruktur untuk pengguna. Todo membawa nomor revisi dan disuntik ulang setelah kompresi H2.

### R15. Delegasi yang lebih kuat
- Status: [x] selesai. Budget, schema, kontrak, worktree, background delegasi; DelegateRunner dan builtin_delegate belum di-wire.
Tambahan untuk delegate (sekarang `MAX_ACTIVE_WORKERS=2`):
- Mode latar: langsung mengembalikan handle, dan hasilnya datang sebagai putaran baru, tidak di tengah putaran (`tools/async_delegation.py`).
- Kontrak output: anak menerima skema, induk memvalidasi, dan retry hanya sekali sambil mengutip galatnya (`tools/delegation_output_schema.py`).
- Anggaran iterasi: induk 500, anak 50, dengan pengembalian sisa (`agent/iteration_budget.py`).
- Isolasi git worktree, yang hanya dihapus kalau terbukti bersih (`tools/subagent_worktree.py`).

### R16. Judul otomatis dua tahap
- Status: [x] selesai. Judul otomatis (Derived < Llm < User); belum di-wire ke threads/store dan app. Disambung: judul turunan dipasang saat pesan pertama, judul LLM diminta di latar saat run berhenti (`title_flow.rs`), rename dengan klik ganda di sidebar menandai judul User.
Tiruan `agent/title_generator.py`. Judul instan dari aturan, lalu ditingkatkan oleh model murah. Prioritasnya turunan, lalu LLM, lalu pengguna, jadi suntingan pengguna tidak pernah tertimpa.

### R17. Penyaring tag think saat streaming
- Status: [x] selesai. Think scrubber; belum dipasang di streaming. Disambung: `SseAccumulator` menyaring konten streaming lewat `ThinkScrubber`. Jalur non-streaming dan model CLI belum disaring.
Tiruan `agent/think_scrubber.py`. Tag `<think>` yang baru separuh ditahan dulu saat streaming.

### R18. Tombol darurat
- Status: [x] selesai. Marker ESTOP dan gate scheduler; gateway belum ada, PauseGate baru API. Disambung: marker ESTOP di `config_dir/ESTOP` menahan job terjadwal dan run non-interaktif, ops `agentEstopOn/Off/Status`, status ikut di hydrate. Belum ada tombol UI. UI baru: Tombol ESTOP ada di topbar UI.
Tiruan `agent/estop.py`. Satu file penanda menghentikan jadwal dan pekerjaan gateway yang baru.

### R19. Izin tulis memori dan skill, plus asal-usul
- Status: [x] selesai. Gate izin tulis dan provenance skill; belum di-wire ke penulis memori/skill. Disambung: tulisan memori dan skill melewati `write_guard.rs`, ditahan di `PendingStore` bila setelan `agent_memory_write_approval`/`agent_skill_write_approval` aktif (toggle di Pengaturan), disetujui di halaman Izin. Provenance dipasang di create/commit/learn skill.
Tiruan `tools/write_approval.py` dan `tools/skill_provenance.py`. Tulisan lintas sesi ditahan untuk disetujui. Skill ditandai buatan agent atau permintaan pengguna.

### R20. Pemindai pola ancaman dan redaksi rahasia
- Status: [x] selesai. Pustaka pola ancaman dan redaksi 6/4; belum dipasang di konteks, memori, dan hasil tool. Disambung: semua observasi diredaksi di `push_observation`, tulisan memori ditolak bila cocok pola ancaman dan diredaksi bila tidak, isi skill dan file konteks diberi peringatan tanpa dibuang.
Tiruan `tools/threat_patterns.py` dan `agent/redact.py`. Satu pustaka regex untuk promptware, eksfiltrasi, dan pembajakan peran, yang dipakai di konteks, memori, dan hasil tool. Token pendek disamarkan penuh, token panjang menyisakan 6 karakter awal dan 4 karakter akhir.

### R21. Hook shell
- Status: [x] selesai. Hook shell pre/post dengan consent; belum di-wire ke dispatch tool dan app. Disambung: hook dari `config_dir/shell-hooks.json`, izin pertama lewat kartu izin yang ada, pre-hook di `admit_action` (exit 2 blokir), post-hook setelah outcome. Pre-hook belum bisa mengubah argumen.
Tiruan `agent/shell_hooks.py`. Hook sebelum dan sesudah tool lewat JSON di stdin dan stdout. Exit code 2 berarti blokir, dan izin diminta saat pertama dipakai.

### R22. Rujukan @
- Status: [x] selesai. Ekspansi rujukan @; DiffPort/UrlPort belum punya adapter, belum di-wire ke prompt. Disambung: `@file:`, `@folder:`, `@diff`, `@url:` dibentangkan di jalur chat (`refs_flow`) dengan adapter `GitDiffPort` dan `WebUrlPort`, file dijail ke workspace.
Tiruan `agent/context_references.py`. `@file:`, `@folder:`, `@diff`, dan `@url:` dibentangkan di dalam prompt.

### R23. Registri model dan reset rate limit
- Status: [x] selesai. Breaker memakai reset dari header (maks 4 jam) dan tolak per sesi sudah di-wire; registri models.dev baru API tanpa adapter HTTP dan cache disk. UI baru: Registri models.dev punya adapter HTTP dan cache, tampil di halaman LLM.
Tiruan `agent/models_dev.py`, `agent/rate_limit_tracker.py`, dan `agent/fallback_cooldown.py`. Registri models.dev memakai stale-while-revalidate, ETag, dan backoff 5 menit. `llm/breaker.rs` memakai waktu reset dari header rate limit, bukan cooldown tetap, dan model yang ditolak karena hak akses ditandai per sesi.

### R24. Kurator skill dan memori beku
- Status: [x] selesai (API saja). Curator idle-trigger (ClockPort), usage sidecar .usage.json, transisi active/stale/archived, arsip ke skills/.archive tanpa hapus, skip pinned, hanya skill agent-made (provenance R19), FrozenMemory snapshot. Gap: belum di-wire ke runtime/app (tick, record_use, FrozenMemory di system prompt), pass konsolidasi LLM dan laporan curator belum diport, view count belum ada. Disambung: `use_skill` mencatat pemakaian, kurator dicek tiap 60 detik saat agent diam (hanya mengarsipkan), memori diambil sebagai `FrozenMemory` di awal run. Pass konsolidasi LLM belum ada.
Tiruan `agent/curator.py` dan `tools/skill_usage.py`. Dipicu oleh masa diam, bukan cron. Skill diarsipkan, tidak dihapus. Yang dipin dilewati, dan hanya skill buatan agent yang disentuh (R19). Data pemakaian disimpan di sidecar `.usage.json`. Memori diambil sebagai snapshot beku di awal sesi supaya cache tetap stabil. Ini menggantikan L-H9.

## Fase 5. Besar dan sisa plan lama

### M7. Brankas kunci di keyring OS
- Status: [x] selesai. Modul `vault` (keyring Secret Service + fallback file 0600, migrasi otomatis dari secrets.json), 7 tes. Celah: belum ada tes keyring live, teks di `memory/dedupe.rs` dan `embeddings.rs` masih menyebut secrets.json, belum ada penjaga penulis bersamaan.
Keychain. Pakai Secret Service lewat crate `keyring`, dengan cadangan file 0600. `secrets.json` dipindahkan ke sini.

### M8. Registri tool terpadu
- Status: [x] selesai. Modul `tool_registry` (spec, validasi skema, risiko dari consent_spec, audit penolakan), dispatch memakai `ToolRegistry::builtin().admit`, 11 tes. Celah: validasi baru untuk tool `mcp`, consent masih jalur lama, executor browser/desktop dan runner MCP belum lewat registri, tool MCP/WebMCP live belum didaftarkan, panggilan read-only sukses belum diaudit. UI baru: Panggilan tool live ikut diaudit lewat registri.
Toolbus. Satu registri bertipe untuk agent, MCP, dan browser, dengan validasi argumen, tingkat risiko per tool, dan audit di satu tempat. Sekarang `approval/risk.rs` dan `audit.rs` dipasang terpisah di setiap jalur.

### M9. Impor skill dari agent lain
- Status: [x] selesai. Modul `skills::import` (scan sumber agent lain, batas 256 KiB, provenance `imported`), 5 tes. Celah: belum ada command Tauri, skill bersarang diratakan tanpa file pendukung, nama sama dari dua agent dianggap konflik. UI baru: Halaman Skill di UI dengan impor dari agent lain.
Perintah opt-in yang hanya membaca, untuk mengimpor skill dari `~/.claude`, `~/.codex`, `~/.gemini`, `~/.hermes`, dan `~/.agents`. Aturan tes `never_reads_other_agent_skill_folders` tetap berlaku untuk pencarian otomatis.

### M10. Lapisan i18n
- Status: [x] selesai. `Locale` English/Indonesian, `tr`/`tr_render` dengan fallback English lalu key, `AGENTIC_LOCALE`, 10 tes. Celah: belum ada setting tersimpan, sekitar 236 call site belum dimigrasi. `init_locale_from_env` dipanggil saat app start. UI baru: Bahasa tersimpan di Pengaturan. Sekitar 31 string log masih literal.
I18n, dibangun di atas modul teks dari A9.

### Cek kecil dari prompt
- Status: [x] selesai. Kedua aturan sudah ada di `assets/prompts/system.md` baris 63-64, tidak perlu perubahan.
Pastikan `system.md` memuat dua aturan: berhenti minta lanjut setelah dua kali lanjut tanpa kemajuan, dan jangan memasukkan `inspect_visual`, `wait_for`, atau `navigate` ke dalam batch. Tambahkan kalau belum ada.

### L. Sisa plan lama yang belum dikerjakan
Masing-masing baru diperinci saat akan dikerjakan:
- L-F1. Model teks bisa melihat: penomoran elemen, laporan perubahan layar, membaca grafik dan tabel.
  - Status: [x] selesai. Modul `marks` (click_mark/type_mark/hover_mark via `data-agentic-mark`, cek snapshot basi), `screen_diff` ("tidak ada perubahan") dengan `guard/stagnation`, `table_text`, dan `vision/chart` (grafik batang "perkiraan"). Celah: `marks.js` belum diuji di browser nyata, `table_to_text` belum disambung ke ekstraksi tabel, grafik hanya batang vertikal sederhana. UI baru: Tabel halaman disambung ke ekstraksi agent.
- L-F2. Model teks bisa mendengar.
  - Status: [x] selesai. Pipeline `audio` di agentic-linux (deteksi, potong, format), port `transcribe` + job, indeks transkrip di memori, tool `transcribe_tab`. Celah: model lewat env `AGENTIC_WHISPER_MODEL`, belum masuk consent_spec dan tool_search, timestamp akhir chunk terakhir nominal, audio tab butuh URL media. UI baru: Model whisper diatur di Pengaturan, tidak lagi lewat env saja.
- L-F3. Belajar dari contoh pengguna.
  - Status: [x] selesai. Modul `skills::example` (rekam, redaksi rahasia, peringkat selector, belajar jadi skill `dicontohkan`), `recorder.js` dan command `recorder_start`/`recorder_stop`. Celah: belum ada tombol UI, JS dan command belum dites, stop kembali sebelum belajar selesai, merekam tab aktif bukan tab agen. UI baru: Tombol Rekam contoh di topbar memanggil recorder_start/stop.
- L-F4. Bekerja di akun yang sudah login.
  - Status: [x] selesai. Daftar situs login per pengguna (`accounts.json`), penjaga kata sandi di `admit_action`, 3 skill akun baru. Celah: belum ada UI kelola daftar, deteksi risiko dan penjaga masih berbasis kata kunci. UI baru: Halaman Akun di UI untuk kelola daftar situs login.
- L-F5. Mengendalikan aplikasi desktop Linux.
  - Status: [x] selesai. Modul `desktop/accessibility` (AT-SPI via python3 gi, filter, fallback, penomoran, `click_mark` desktop), 2 skill desktop. Celah: belum disambung ke tool/dispatch, AT-SPI belum dites di bus nyata, koordinat fallback tanpa offset `ScreenArea`, state ACTIVE di Wayland bisa hilang, mark tidak dibatalkan oleh aksi lain. UI baru: Mark desktop disambung ke tool agent. AT-SPI belum dites di perangkat nyata.
- L-F6. Memantau halaman.
  - Status: [x] selesai. Modul `watch` (spec, parse angka/kondisi, cek ringan lalu fallback browser, notifier, simpan JSON) dan tool `watch_page` (add/list/stop) via scheduler, maks 10 pantauan, interval min 60 dtk. Celah: belum ada adapter nyata fetch/browser/notifikasi desktop, notifikasi HP belum, app belum membuat `WatchService`, selector hanya bentuk sederhana, teks log belum di i18n. Disambung: `watch_setup.rs` membuat `WatchService` dengan fetch HTTP publik dan notifier panel + `notify-send`, pengecekan jalan di thread terpisah. Fallback browser belum ada. UI baru: Halaman Pantau di UI.
- L-F7. Hemat untuk laptop biasa (memakai pola jeda saat tersembunyi dari M3).
  - Status: [x] selesai. Modul `llm/saving` (klasifikasi tugas, `SavingPolicy`, `route_task` Local/Cheap/Main, `SavingsTracker`) dan `agentic-linux/system/ram` (`ProcMemInfo`), hemat ≥30% pada beban campuran palsu. Celah: belum disambung ke loop agen/klien LLM, belum ada field pengaturan, belum ada UI halaman pemakaian, klasifikasi hanya kata kunci. UI baru: Mode hemat disambung ke loop utama dan tampil di halaman LLM. Belum merutekan panggilan bantu.
- L-F8. Putar ulang dan batalkan.
  - Status: [x] selesai. Modul `replay` (simpan langkah + thumbnail port, deteksi aksi tak terbalikkan, undo file, lanjut dari langkah) dan `purge_replay` batas 256 MiB. Celah: belum disambung ke loop agen, belum ada Thumbnailer nyata, belum ada ops/UI app, `purge_replay` belum dipanggil, deteksi tak terbalikkan heuristik. UI baru: Replay disambung ke loop agen, halaman Replay dengan undo dan lanjut. Belum ada thumbnail desktop, lanjut belum menavigasi.
- L-F9. Mode parental: profil, penyaring, izin orang tua, batas waktu, laporan, mode belajar, pengaman.
  - Status: [x] selesai. Modul `parental` (profil + PIN hash bersalt, sesi orang tua, penyaring 7 kategori 3 lapis, safe search, antrean izin, kuota/jam tidur/jam belajar, laporan harian, mode belajar, pengaman chat/tool/halaman). Celah: belum ada UI app, belum dipanggil runtime/tool browser, laporan belum terjadwal, `AuditLog` belum dipakai, daftar kata/host masih kecil, deteksi heuristik. UI baru: Mode orang tua ditegakkan di runtime (`parental_refuses` di dispatch, tick parental), halaman dengan PIN, kebijakan, antrean izin, dan laporan. Path namespace anak belum dipakai, belum ada op ganti PIN atau tambah menit.
- L-H4. Kunci API bergilir.
  - Status: [x] selesai. `KeyPool`/`KeyPoolSet` (mask kunci, cooldown 60 dtk rate limit / 3600 dtk kuota, `with_rotation`, tampilan kuota dari header). Celah: belum disambung ke `LlmClient`/failover, belum ada field pengaturan, breaker dan endpoint slot belum per kunci, klasifikasi gagal berbasis teks, `from_vault` belum dites. UI baru: Rotasi kunci disambung ke klien LLM dan dikelola di halaman LLM.
- L-H5. Kode yang memanggil tool.
  - Status: [x] selesai. Modul `script_rpc` (protokol JSON per baris, batas 100 panggilan / 64 KiB keluaran / 16 KiB per baris, allowlist cocok dengan tool yang ada, tiap panggilan lewat `Approvals` deny-by-default), tool `run_script` di skema, runner bwrap streaming di agentic-linux, jembatan `ScriptCall` ke runtime sehingga skrip bisa memanggil tool browser lewat `ActionExecutor`. Celah: belum ada prompt izin interaktif (yang tidak tercakup izin tersimpan atau auto-allow ditolak), hanya satu panggilan jembatan sekaligus, baru Python yang jalan nyata, belum ada backend docker, belum dites dengan browser nyata (hanya fake). UI baru: Izin skrip interaktif lewat kartu izin. Pilihan Selalu belum terbawa ke izin skrip itu sendiri.
- L-H7. Profil pengguna.
  - Status: [x] selesai. `memory::profile` (pengingat rapikan tiap 10 sesi atau 80% anggaran, `ProfileTidier`, izin belajar default mati, belajar situs dan format file favorit dari 5 kunjungan, lihat dan hapus profil). Celah: belum ada UI, belum disambung ke awal/akhir sesi, belum ada tidier berbasis LLM, entri yang dipelajari tidak pernah dihapus otomatis. UI baru: Halaman Profil pengguna di UI, disambung ke awal dan akhir sesi. Tidier masih berbasis dedupe.
- L-H8. File konteks (sebagian dicakup R13).
  - Status: [x] selesai. `context_files` (blok AGENTS.md proyek, kepribadian SOUL.md, catatan per situs dengan fallback domain induk). AGENTS.md workspace dan SOUL.md config disambung ke prompt chat app lewat `compose_context`. Celah: catatan per situs belum disambung ke browser, belum ada UI edit. UI baru: Catatan situs disambung ke `PageAwareLlm` dan punya halaman edit.
- L-H10. Format SKILL.md dan hub.
  - Status: [x] selesai. `skills::export` (parse dan render SKILL.md, ekspor ke `<tujuan>/<slug>/SKILL.md`, scrub rahasia, query URL, email, telepon, path home, nilai ketikan). Celah: belum ada klien hub, belum ada impor folder SKILL.md hasil ekspor, scrub berbasis regex, belum ada UI. UI baru: Ekspor skill dari halaman Skill.
- L-H11. Gateway pesan.
  - Status: [x] selesai. `gateway` (trait `MessagePlatform`, allowlist chat, tombol Setuju/Tolak, adapter gate dan parental, router dengan voice ke transkripsi, payload dan parser Telegram, token dari vault). Celah: belum ada transport HTTP nyata dan loop polling, belum upload screenshot lokal, belum WhatsApp/Discord, allowlist dan token belum ke pengaturan, alur gate belum memanggil `GateApprovals::request`. UI baru: Transport Telegram dan halaman Gateway. Belum memecah pesan 4096 karakter, `ParentalResolver` belum dipasang.
- L-H12. Jadwal tanpa LLM dan pengiriman hasil.
  - Status: [x] selesai. `JobKind` Prompt/Script/Skill dan `DeliveryTarget` di job (serde default), `add_no_llm`, `ScriptJobRunner`, `SkillReplayPort` dengan `StepFallback`, `ScheduledJobExecutor`, `DeliveryPort`/`PlatformDelivery`, `AgentRuntime::with_job_executor`. Celah: belum ada executor produksi, app belum menyambung `with_job_executor` dan `PlatformDelivery`, belum ada tes `run_due_schedule` tingkat agen, log job script dan skill menampilkan prompt kosong. Disambung: `ProductionJobExecutor` menjalankan job script lewat `LinuxScriptLauncher` di thread terpisah dan mengirim hasil ke panel; job skill memulai run agent terjadwal yang memuat skill. Log job kini menampilkan isi job. UI baru: Halaman Jadwal di UI.
- L-H13. Tujuan jangka panjang dan Kanban.
  - Status: [x] selesai. Modul `goals` (tipe goal dan kartu Kanban, store dengan file lock, adapter delegasi, status goal otomatis dari kartu, kartu pindah otomatis dari hasil delegasi, validasi id replay, bukti dan outcome), tool `goal_board`, ops app list/create/add card/move card. Celah: `link_evidence` lama masih tanpa validasi, lock hanya advisory dan lokal, belum ada UI, app belum dijalankan, belum ada tes runtime penuh `accept_delegate`. UI baru: Halaman Tujuan dengan papan Kanban.
- L-H14. Rollback file.
  - Status: [x] selesai. `checkpoint::shadow` disambung ke loop agen, tool `rollback`, dan ops app, riwayat dipotong setelah rollback, index rusak fallback ke snapshot replay. Celah: tukar folder↔file, restore symlink, dan pemotongan saat gagal sebagian belum ditangani, objek git tetap tersisa, organize di luar workspace tidak di-checkpoint, prefix artifacts belum jelas, CLI dan selftest belum disambung, belum ada UI. UI baru: Halaman Rollback di UI.
- L-H15. Proxy egress (brankasnya di M7).
  - Status: [x] selesai. `vault::egress` disambung lewat hub egress ke bridge dan app, policy host disimpan, rahasia ter-encode diredaksi, cache vault. Celah: hanya placeholder rahasia terdaftar yang dikenali, swap browser, form, dan header belum ada, fetch worker dan install belum disambung, hanya GET, belum ada UI, belum ada adapter Bitwarden/1Password. UI baru: Halaman Egress di UI.
- L-H16. Suara.
  - Status: [x] selesai. `audio` di agentic-linux dengan recorder pw-record, player pw-play, tabel narasi lebih lengkap, toggle parental, dan narasi disambung ke app. Celah: belum ada toggle di frontend, recorder dan clock belum disambung, belum ada cancel atau antrean, Piper, pw-play, dan pw-record asli belum pernah dijalankan, ganti setting butuh rebuild. UI baru: Tombol tahan untuk bicara di composer dan toggle narasi di Pengaturan. Belum dicoba dengan pw-record asli.
- L-H17. Dokumen dan gambar.
  - Status: [x] selesai. Modul `documents` (ekstraksi PDF/DOCX/XLSX ke teks dan tabel, PDF hasil scan lewat port rasterizer dan OCR dengan peta visual, pemilihan provider gambar berlabel `image`), tool `read_document` dan `generate_image`, adapter nyata pdftotext/unzip/pdftoppm/OCR di agentic-linux, `HttpImageGenerator`, nama sheet XLSX dari relasi workbook, disambung ke app. Celah: memakai binary `unzip`, butuh poppler, unzip, dan tesseract terpasang, belum dites pada file nyata, folder temp rasterizer tidak dibersihkan, sambungan app baru dicek kompilasi.
- L-H18. Profil dan banyak agent.
  - Status: [x] selesai. Modul `profiles` (AgentProfile Personal/Work/Child/Parent, store berindeks, path data, namespace vault per profil di keyring, folder sesi browser per profil, `resume_parent`), migrasi data lama ke profil default, hapus, ganti nama, ubah jenis, ops app untuk profil. Celah: error migrasi diabaikan, `switchProfile` ke profil Parent memberi `ParentRequired`, migrasi menyalin folder besar, belum ada UI. UI baru: Halaman Profil agent di UI.
- L-H19. CLI dan API, termasuk Agentic sebagai server MCP.
  - Status: [x] selesai. Crate `agentic-cli` (binary `agentic`: `run`, `serve` API kompatibel OpenAI di 127.0.0.1:8787 dengan token dari `--token-file` atau `AGENTIC_API_TOKEN`, streaming SSE, timeout 408/504, `mcp` server stdio), `HeadlessRunner` dengan runtime nyata dan aksi berisiko ditolak kecuali `--yes`. Celah: mode headless belum punya tool browser, desktop, MCP, penjadwal, dan delegasi, SSE sekali kirim tanpa keep-alive, jalur tolak tanpa `--yes` belum dites.
- L-H20. Doctor, update, dan impor.
  - Status: [x] selesai. `doctor`, `update`, dan impor MCP dengan port nyata, parser TOML penuh, sumber skill Cursor, disambung ke CLI (`agentic doctor`) dan ops app. Celah: update hanya cek tanpa installer, laporan API key belum ada, `browser_connected=false`, perbaikan hanya panduan, belum dukung `.mdc`, belum ada UI, fetch jaringan belum dites, ops app tanpa tes. UI baru: Halaman Doctor dan impor MCP di UI.
- L-H21. Ekspor trajectory.
  - Status: [x] selesai. `checkpoint::trajectory` (ekspor riwayat sesi dengan `scrub_for_export`, observasi replay dan URL disertakan, query dihapus untuk semua skema, gambar opsional base64, file output tidak ditimpa tanpa `--force`), perintah CLI `agentic export-trajectory`, ops app. Celah: `irreversible` dipakai sebagai tanda sensitif, screenshot tidak diburamkan, gambar base64 bisa memuat data pribadi bila diaktifkan, `export_for_paths` belum dites langsung, belum ada UI. UI baru: Ekspor trajectory dari UI.
- L-H22. Mixture of Agents.
  - Status: [x] selesai. Modul `llm/mixture` (beberapa model menjawab paralel lalu agregator menggabungkan, `MixtureCaller`, langkah mixture di loop agen), pengaturan `agent_mixture` mati secara default. Celah: belum ada UI pengaturan, `BridgeCaller` belum dites dengan model nyata.

## Tidak diambil

- Mashup canvas, mesin userscript, dan penemuan node LAN. Ketiganya fitur peramban, bukan fitur agent.
