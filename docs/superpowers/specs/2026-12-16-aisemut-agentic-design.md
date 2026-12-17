# AISemut_Agentic — Design Spec

Tanggal: 2026-12-16
Status: draft, menunggu persetujuan

## 1. Intent

AISemut_Agentic adalah clone utuh dari **Mochi agent** milik Slancar, dipisahkan dari browser Slancar menjadi aplikasi desktop Linux yang berdiri sendiri. Agent menyetir browser tertanam, file, kode, desktop, skill, dan MCP dengan alur yang sama persis dengan Mochi.

Ini fondasi. Setelah clone selesai dan setia, tugas berikutnya adalah upgrade di atasnya. Karena itu struktur kode harus modular dan mudah dikembangkan.

Sumber kebenaran perilaku: repo Slancar di `/run/media/muhammadfaisalrahman/Lexar_2TB/Linux-Ubuntu/AI_Semut/Slancar`, terutama `src/agent.rs`, `src/ui_agent.html`, `crates/slancar-core/src/*`, `linux/src/main.rs`, dan `docs/mochi-agent-test-matrix.md`. Repo Slancar **read-only**, tidak boleh diubah.

## 2. Goals

- Semua perilaku Mochi direplikasi: loop ReAct, 91 tool, approval, guard, handoff, checkpoint, memory, skill, MCP, harness, scheduler, delegate, dan UI panel agent.
- Fitur khusus macOS punya padanan Linux. Tidak ada fitur yang hilang.
- Berjalan dengan model lokal Qwen4-35B-A3B di server llama.cpp kroombox, dan tetap mendukung semua provider Mochi.
- Celah yang ditemukan di Mochi ikut diperbaiki (bagian 11).
- Semua kasus di `docs/mochi-agent-test-matrix.md` (C01–C31) lolos di clone.

## 3. Non-goals

- Fitur browser Slancar yang bukan bagian agent tidak dibawa: tema, ekstensi, cobrowse, sync, downloads manager penuh, thumbnail tab, mini/fly window.
- Maskot/pet Mochi (`src/mochi.rs`, jendela Lottie dan speech bubble) tidak ikut. Keputusan user: agent saja. Bisa jadi upgrade nanti.
- Tidak ada build macOS atau Windows di v1. Target Linux (Ubuntu, GNOME, Wayland).
- Tidak ada fitur baru di luar Mochi pada fase clone. Upgrade adalah tugas terpisah.
- Relay chat ke LAN compute node (`chat_via_node`, `ai.rs:154`) tidak dibawa. Keputusan P04-T10: fungsi itu bagian fitur node Slancar (`slancar --node-server`, setting `offload_chat`/`offload_base`/`offload_token`, default mati), bukan bagian loop agent. Loop utama Mochi memakai jalur stream yang tidak pernah melewati node; hanya panggilan sampingan non-stream (`ai::chat`: worker `delegate_task` dan draf skill) yang mencobanya lebih dulu, lalu jatuh ke router model biasa. Di clone, panggilan sampingan itu langsung lewat `llm::router` dan antre di `llm::slots`, jadi perilaku agent tetap sama saat offload mati (default Mochi).

## 4. Anti-goals

- Clone yang "mirip" tapi berbeda alur. Jika Mochi melakukan X di urutan tertentu, clone melakukan hal yang sama, kecuali perbaikan celah yang tercatat.
- API key atau secret masuk ke repo atau log.
- File kode lebih dari 200 baris, atau komentar dalam bentuk apa pun (aturan `~/.claude/CLAUDE.md`).

## 5. Constraints

- **Bahasa:** Rust edition 2024, sama dengan Slancar.
- **Aturan kode (CLAUDE.md):** nol komentar di semua file (termasuk `//`, `///`, `//!`, `<!-- -->`, komentar TOML/JSON/CSS/JS), setiap file kode di bawah 200 baris, fungsi kecil, early return, tanpa magic number (pakai konstanta bernama), tanpa dead code, tanpa debug output.
- **Lingkungan:** GNOME di Wayland. `xdotool` tidak dapat dipakai. Tersedia: `tesseract`, `bwrap`, `docker`, `grim` (tidak jalan di GNOME). Belum terpasang: Rust toolchain, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`.
- **Model uji:** llama.cpp `llama-server` di `http://100.90.80.90:8090/v1`, model Qwen4-35B-A3B Q4_K_M. Hasil uji:
  - tool calling native jalan, `finish_reason: tool_calls`
  - SSE streaming jalan
  - `reasoning_content` terpisah dari `content`
  - konteks 262.144 token
  - sekitar 39 token per detik
  - text-only, tanpa vision
  - `total_slots: 1`, request diproses satu per satu
- **Secret:** API key disimpan di file secrets lokal dengan permission 0600 di data dir, tidak di settings yang bisa di-commit, tidak di log, tidak di audit.

## 6. Approaches

| | Pendekatan | Trade-off | Keputusan |
|---|---|---|---|
| A | **Tauri 2 + WebKitGTK** | Sama dengan port `linux/` Slancar, pola tab dan IPC sudah terbukti. `with_webview` memberi akses ke `webkit2gtk::WebView::evaluate_javascript` sehingga hasil JS kembali langsung seperti `evaluateJavaScript` di Mochi. Multi-webview masih fitur `unstable` Tauri. | **Dipilih user** |
| B | GTK + WebKitGTK langsung | Paling dekat dengan gaya Mochi yang hand-rolled di AppKit, kontrol penuh. Jendela, tab, IPC, dan build harus ditulis sendiri, jauh lebih banyak kode. | Ditolak |
| C | Chromium via CDP | Otomasi kuat, tapi engine berbeda dari Mochi (WebKit). Bukan clone setia. | Dibuang |

## 7. Arsitektur

Workspace Cargo dengan tiga crate dan satu folder aset UI.

```
Agentic/
  Cargo.toml
  crates/
    agentic-core/
    agentic-linux/
  app/
    Cargo.toml
    tauri.conf.json
    src/
    ui/
  docs/
```

- **`agentic-core`**: logika murni tanpa Tauri, mirror dari `slancar-core` ditambah logika loop dari `src/agent.rs`. Semua yang bisa diuji tanpa jendela ada di sini. Async dengan `tokio`, HTTP dengan `reqwest` (stream SSE), JSON dengan `serde_json`.
- **`agentic-linux`**: padanan fitur platform macOS untuk Linux: kontrol desktop, screenshot, OCR, buka aplikasi, sandbox.
- **`app`**: shell Tauri 2: jendela, tab browser, jembatan JS, ticker agent, IPC ke panel UI.
- **`app/ui`**: panel agent, port dari `src/ui_agent.html`, dipecah jadi file HTML, CSS, dan JS yang masing-masing di bawah 200 baris.

Batas antar-lapisan: `agentic-core` mendefinisikan trait `BrowserPort`, `DesktopPort`, `UiPort`, dan `ClockPort`. `app` dan `agentic-linux` mengimplementasikannya. Dengan begitu loop bisa diuji dengan port palsu.

## 8. Pemetaan modul Mochi ke clone

Setiap baris di bawah menjadi satu folder modul berisi beberapa file kecil (di bawah 200 baris per file).

### 8.1 `agentic-core`

| Modul clone | Sumber Mochi | Isi |
|---|---|---|
| `llm::provider` | `ai.rs` | 11 provider OpenAI-compatible: openai, openrouter, groq, deepseek, mistral, xai, together, fireworks, gemini, ollama `127.0.0.1:11434`, lmstudio `127.0.0.1:1234`, plus custom |
| `llm::request` | `ai.rs` | body: `temperature` 0.2, `tool_choice: auto`, `reasoning_effort` opsional |
| `llm::stream` | `ai.rs` `chat_with_options_stream_aux` | parser SSE: delta content, delta `reasoning_content`, delta `tool_calls`, usage |
| `llm::errors` | `ai.rs` | klasifikasi ContextLimit, ToolsUnsupported, PermanentModel, Transient, BadRequest |
| `llm::breaker` | `ai.rs` | circuit breaker: 300 dtk setelah error permanen, 120 dtk setelah 3 transient |
| `llm::router` | `ai.rs` `route_models` | mode Priority, RoundRobin, PriorityRoundRobin; prioritas model vision bila ada gambar; cek kapasitas konteks; stream gagal diulang non-stream dengan model sama |
| `llm::slots` | baru | antrean per endpoint sesuai `total_slots`, agar panggilan sampingan tidak tabrakan di server satu slot |
| `agent::state` | `agent_state.rs`, struct `Agent` di `agent.rs:905` | status run, messages, milestones, pending action, counters |
| `agent::tick` | `agent_tick` `agent.rs:4527` | state machine tick 0,5 dtk dan flush stream 0,1 dtk, watchdog lebih dari 20 tick macet |
| `agent::advance` | `agent_advance` `agent.rs:5036` | ambil snapshot halaman, susun prompt, kirim ke LLM di task terpisah |
| `agent::reply` | `handle_agent_reply` `5451`, `tool_call_to_action`, `extract_json` | ubah tool_calls native atau JSON di teks menjadi aksi; satu pesan `role:tool` per tool call |
| `agent::dispatch` | `dispatch_next_tool_call` `5425`, `execute_agent_action` `5475` | router aksi ke handler per kategori, penjadwalan `pending_at` |
| `agent::chat` | `agent_start` `3770`, `agent_chat` `4059` | mulai run, lanjut chat, panggil `new_run_file` (celah Mochi diperbaiki) |
| `prompt::system` | `SYSTEM_PROMPT` `172` dan prompt PYTHON, VERIFY, CODING_ANIMATION, STANDARDS | teks prompt disalin verbatim sebagai file `.md` aset, dimuat lewat `include_str!` |
| `prompt::dynamic` | `build_dynamic_system_prompt` `4994` | gabung memory, skill hits, MCP, preflight, overlay harness, runtime state (milestone ✓●✕○, handoff, blok `isNearLimit`) |
| `tools::schema` | `agent_tools.rs` `openai_tools()` | 91 skema tool, dipecah per kategori (bagian 9) |
| `context::hygiene` | `context.rs` | `prune_visual_context(4)`, `compact_page_observations(1)` dengan stub `obs#N`, `compress_history(keep_tail=10)` saat lebih dari 14 pesan, `near_token_limit` di atas 26.000 karakter |
| `guard::stagnation` | `StagnationGuard` | signature sama dan fingerprint tidak berubah: 2 kali berarti SwitchStrategy dengan peringatan ANTI-LOOP dan `failed_actions` maks 8; 3 kali atau lebih berarti PauseForUser |
| `guard::retry` | `RetryBudget`, `classify_failure` | 2 retry per aksi, 6 per run, backoff `min(400·2^(n-1), 3200)` ms; AuthRequired dan Blocked tidak diulang |
| `guard::verify` | verify gate di `done` | tolak `done` bila milestone belum selesai atau ada perubahan state tanpa verifikasi; satu kali nag |
| `approval::risk` | `approvals.rs`, `agent_consent_risk` `5237` | level Read, Write, External; host sensitif (bank, pembayaran, login) |
| `approval::gate` | `agent_allow_pending` `5325`, `agent_deny_pending` `5376` | urutan `allow_once`, lalu `allow_all`/`agent_auto_allow`, lalu `approvals::need`; Allow, Always, Deny; kedaluwarsa bila tab atau URL berubah |
| `approval::audit` | `audit.jsonl` | log keputusan, dipotong di 1 MiB |
| `handoff` | `HandoffState`, `agent_trigger_handoff` `4411` | dipicu soft step limit (default 40), `need_continuation`, atau error konteks/model; messages diganti `[system, handoff.to_prompt()]` |
| `checkpoint` | `RunCheckpoint` | simpan ke `agent-runs/run-*.json` |
| `memory` | `agent_memory.rs` | `USER.md` 2000 karakter, `MEMORY.md` 4000 karakter, format bullet; tool `remember`, `memory`, `memory_search`, `session_search` |
| `skills::discovery` | `agent.rs:2666` | hanya direktori milik aplikasi: `~/.local/share/aisemut-agentic/skills`. Tidak membaca folder skill agent lain (`~/.claude`, `~/.codex`, `~/.gemini`, `~/.cursor`, `~/.kilo`, `~/.hermes`, `~/.agents`). Frontmatter dibaca dari 4 KB pertama |
| `skills::rank` | `agent.rs` | skor: nama persis +50, nama mengandung query +12, per-term nama +6/+5, heading +3/+2, deskripsi dan tag +2, body +1, ledger +4 sukses tinggi, −3 needs-review |
| `skills::ledger` | `skill_ledger.rs` | `skill_ledger.json`, `learn_skill`, `evolve_skill`, `skill_stats` |
| `mcp::config` | `mcp.rs` | hanya `mcp.json` milik aplikasi di config dir; tidak membaca config MCP Claude, Cursor, Gemini, atau Kilo |
| `mcp::stdio` | `mcp.rs` | protokol `2024-11-05`; sesi proses persisten per server (perbaikan celah) |
| `mcp::http` | `mcp.rs` | streamable HTTP dengan `initialize` dan session id (perbaikan celah), OAuth 2.1 PKCE dan DCR |
| `mcp::sampling` | `mcp.rs` | `sampling/createMessage` dilayani lewat `llm::router` |
| `harness` | `harness.rs` | preflight maks 560 karakter, lesson library maks 60, `reflect_contrast` di `done`, `judge_deliverable` untuk output HTML |
| `safety::fence` | `fence_untrusted_content` | dipakai di halaman, web, skill, MCP (perbaikan celah: sekarang selalu di-escape) |
| `safety::injection` | detektor injeksi Mochi | diaktifkan di produksi (perbaikan celah) |
| `net::fetch` | `agent_extra_tools.rs` | fetch aman SSRF: hanya IP publik, pinning resolve, 5 redirect, batas 2 MiB |
| `net::search` | `web_search` | DuckDuckGo HTML, `unwrap_ddg_url` |
| `net::extract` | `web_extract`, `html_to_text` | teks terbaca dan link |
| `files` | `agent_extra_tools.rs` | jail workspace, `allowed_roots`, read, write, patch, list, search, find, organize |
| `scheduler` | `scheduler.rs` | job berulang; `daily:HH:MM` menghormati jam (perbaikan celah); ID unik (perbaikan celah) |
| `delegate` | `delegate_task` | sub-agent terisolasi, maks 2 bersamaan, peran researcher/coder/analyst/reviewer |
| `usage` | `token_stats.rs` | catat token, termasuk panggilan streaming (perbaikan celah) |
| `settings` | `settings.rs` | settings JSON di data dir, secrets terpisah 0600 |
| `toolbus` | `toolbus.rs` | registry handler aksi |

### 8.2 `agentic-linux`

| Fitur Mochi (macOS) | Padanan Linux |
|---|---|
| CGEvent untuk `desktop_move`, `desktop_click`, `desktop_type`, `desktop_key`, `desktop_scroll` | portal `org.freedesktop.portal.RemoteDesktop` lewat crate `ashpd`; GNOME meminta izin sekali, token restore disimpan |
| `desktop_focus` | daftar dan fokus jendela lewat portal atau D-Bus GNOME Shell yang tersedia; bila GNOME menolak, kembalikan error jelas ke model |
| Screenshot layar | portal `org.freedesktop.portal.Screenshot` |
| OCR Apple Vision untuk `screen_text` | `tesseract` CLI |
| `sandbox-exec` untuk Python | `bwrap` (default) atau Docker `--network none`, memori 512 MB, 1 CPU, timeout 1–120 dtk |
| `execute_rust` | `cargo` di dalam sandbox yang sama |
| `open_app`, `open_path` | `gio launch` / `xdg-open` |
| Path data macOS | XDG: `~/.local/share/aisemut-agentic`, config di `~/.config/aisemut-agentic` |

### 8.3 `app` (Tauri 2)

| Modul | Isi |
|---|---|
| `window` | satu jendela utama: tab strip, area webview halaman, panel agent di samping |
| `tabs` | buat, pindah, tutup tab; setiap tab satu `WebviewBuilder` anak (pola `linux/src/main.rs` dan `linux/src/tabs.rs`) |
| `bridge::eval` | `with_webview` ke `webkit2gtk::WebView::evaluate_javascript` dengan callback, dibungkus jadi `async fn eval(&self, js) -> Result<Value>` |
| `bridge::snapshot` | menjalankan `CONTEXT_JS` dan mem-parse hasilnya |
| `bridge::dialog` | tangkap alert, confirm, prompt untuk `handle_dialog` |
| `bridge::upload` | isi `<input type=file>` untuk `upload_file` |
| `bridge::export` | `export_pdf` lewat print operation WebKitGTK, `export_image` lewat snapshot WebKitGTK |
| `ticker` | task `tokio` interval 500 ms dan 100 ms yang memanggil `agent::tick`, pengganti NSTimer |
| `ipc` | perintah dari UI: `agentChat`, `agentAllow`, `agentAlways`, `agentDeny`, `agentStop`, `agentPauseToggle`, dan op lain di `ui_agent.html`; event ke UI: `agentLog`, `agentStatus`, `agentStream`, `agentHydrate` |
| `hot_bookmarks` | penyimpanan JSON lokal untuk `hot_bookmark_add` dan `hot_bookmark_categories` |
| `ai_tab` | `read_ai_tab` membaca isi tab yang membuka layanan AI |

### 8.4 Aset JS halaman

`CONTEXT_JS` (`agent.rs:267`) dan template aksi (`ACTION_TPL` sekitar `agent.rs:365`) disalin ke `app/assets/js/` dan dipecah per fungsi, masing-masing di bawah 200 baris, tanpa komentar. Perilaku dipertahankan:

- maksimal 120 elemen interaktif, ref `data-slancar-ref="eN"` diganti nama `data-agentic-ref="eN"`
- telusuri shadow DOM sampai kedalaman 4, maksimal 160 kandidat
- field password, OTP, kartu ditampilkan `[REDACTED]`
- maksimal 6 canvas, teks sampai 2400 karakter dengan API key disensor
- fingerprint `url|textLen|elemCount|activeTag|text[0..120]`
- dibungkus `<untrusted_page>`

## 9. Daftar tool (91, semua wajib ada)

| Kategori | Tool |
|---|---|
| Rencana | `plan`, `milestone_update`, `todo`, `assert` |
| Interaksi halaman | `click`, `dblclick`, `click_xy`, `hover`, `drag`, `type`, `press`, `shortcut`, `select`, `check`, `scroll`, `batch`, `eval_js`, `upload_file`, `handle_dialog` |
| Navigasi dan tab | `navigate`, `back`, `open_tab`, `switch_tab`, `close_tab`, `list_tabs`, `wait_for`, `wait_selector` |
| Visual | `inspect_visual`, `screenshot`, `screen_text`, `recall_observation` |
| Desktop | `desktop_move`, `desktop_click`, `desktop_type`, `desktop_key`, `desktop_scroll`, `desktop_focus`, `open_app`, `open_path` |
| Render dan export | `render_html`, `render_openui`, `export_pdf`, `export_image` |
| Memori | `memory_search`, `remember`, `memory`, `session_search` |
| Web | `web_search`, `web_extract`, `background_browse` (alias legacy) |
| File | `read_file`, `write_file`, `patch_file`, `list_dir`, `search_files`, `find_files`, `organize_files`, `list_workspace_files`, `read_file_preview` |
| Kode | `run_code`, `execute_python`, `execute_rust` |
| Orkestrasi | `delegate_task`, `schedule` |
| Skill | `list_skills`, `search_skills`, `use_skill`, `create_skill`, `learn_skill`, `evolve_skill`, `patch_skill`, `skill_stats`, `install_skill`, `delete_skill` |
| MCP | `list_mcp`, `mcp_tools`, `mcp`, `mcp_resource`, `mcp_prompt`, `install_mcp`, `remove_mcp`, `webmcp` |
| Integrasi | `opencli`, `paperbanana`, `fibo`, `vector_tools`, `hot_bookmark_add`, `hot_bookmark_categories` |
| Kontrol run | `need_continuation`, `ask_user`, `done` |

Aksi yang ada di dispatcher Mochi tapi tidak di skema tool tetap didukung sebagai alias: `note`, `read_ai_tab`, `inspect_page`, `browser_diagnostics`, `export_download`, `draft_skill`, `commit_skill`, serta nama tombol langsung (`enter`, `tab`, `escape`, panah, huruf, modifier) yang dipetakan ke `press`.

Teks deskripsi dan parameter setiap skema disalin verbatim dari `agent_tools.rs`, dengan "Slancar" diganti "AISemut_Agentic".

## 10. Alur satu langkah agent

```
ticker 500 ms
  └─ agent::tick
       ├─ watchdog: macet > 20 tick → pulihkan
       ├─ ada pending_action? tunggu approval
       ├─ pending_at belum lewat? tunggu
       ├─ ada reply di slot? → agent::reply → agent::dispatch
       │     ├─ approval::gate → Ask: pause, kirim kartu ke UI
       │     ├─ eksekusi handler → observasi
       │     ├─ guard::stagnation, guard::retry
       │     └─ satu pesan role:tool per tool call
       └─ tidak ada reply → agent::advance
             ├─ bridge::snapshot (CONTEXT_JS)
             ├─ context::hygiene
             ├─ prompt::dynamic
             ├─ handoff bila perlu
             └─ spawn llm::router (stream) → reply masuk slot
ticker 100 ms → flush delta stream ke UI (agentStream)
```

## 11. Celah Mochi yang diperbaiki

1. Detektor injeksi aktif di produksi. Saat terdeteksi: model diberi peringatan, UI menampilkan tanda, run tetap jalan (tidak diblokir).
2. Teks halaman, web, skill, dan MCP selalu lewat `fence_untrusted_content`.
3. `install_skill` memakai fetch aman SSRF.
4. MCP stdio memakai satu proses persisten per server, bukan proses baru per panggilan.
5. MCP HTTP menjalankan `initialize` dan menyimpan session id.
6. Scheduler `daily:HH:MM` menghormati jam; ID job unik.
7. Token usage dari panggilan streaming ikut tercatat.
8. `is_read_only` dipakai; `schedule` dan `delegate_task` diberi label risiko yang benar (bukan read-only).
9. `patch_skill`, `evolve_skill`, dan penghapusan/penggantian isi memory melewati gerbang approval. `remember` dan penambahan memory tetap otomatis seperti Mochi.
10. `agent_chat` memanggil `new_run_file`.
11. Watchdog stall (lebih dari 20 tick) tidak menembak saat request LLM masih berjalan. Di Mochi, jawaban model yang lebih lama dari 10 detik memicu `agent_advance` lagi dan mengirim request ganda. Clone menandai request yang sedang berjalan dan mereset `stall` selama itu, sama seperti pola `BG_FETCH_ACTIVE`; batas waktu request 120 detik tetap berlaku.

## 12. Model dan settings default

- Provider default: custom, base URL `http://100.90.80.90:8090/v1`, model id dari `/v1/models`.
- API key dibaca dari file secrets 0600 atau env `AGENTIC_API_KEY`.
- Kapabilitas model dideteksi dari `/v1/models` (`input_modalities`, `n_ctx`) dan `/props` (`total_slots`, `modalities`). Tanpa vision, tool gambar diarahkan ke OCR dan teks, sama seperti Mochi.
- `reasoning_content` ditampilkan di UI sebagai blok pemikiran terpisah, tidak masuk riwayat pesan yang dikirim ulang.

## 13. Pengujian

- **Unit test di `agentic-core`**: parser SSE, klasifikasi error, breaker, router, `extract_json`, `tool_call_to_action`, stagnation, retry, verify gate, approval, hygiene konteks, ranking skill, scheduler, fetch SSRF.
- **Port palsu**: `BrowserPort`, `DesktopPort`, `UiPort`, `ClockPort` palsu untuk menguji loop penuh tanpa jendela.
- **Server LLM palsu**: HTTP lokal yang memutar ulang respons tool call rekaman.
- **Integrasi**: terhadap Qwen kroombox, dijalankan manual dengan flag fitur.
- **Matrix**: C01–C31 dari `docs/mochi-agent-test-matrix.md` disalin ke `docs/test-matrix.md`. Keputusan user: clone dinyatakan selesai hanya bila **semua 31 kasus lolos secara live** di aplikasi sungguhan, bukan hanya fixture. Prasyarat yang harus disiapkan sebelum fase matrix:
  - model dengan vision untuk C26 (Qwen kroombox text-only); bila tidak ada, C26 diuji di jalur fallback alat bantu vision P10-T3
  - skill untuk C21, C25, C28, C29, C30 (huashu, Mixel, Lemo-Opuscar, OpenGame, motion-design) adalah bagian dari 32 skill bawaan Mochi (`DEFAULT_SKILLS`), diport di P10-T2, bukan dipasang lewat `install_skill`
  - API key FIBO untuk C22
  - padanan "in IDE" untuk C28 ditentukan saat fase matrix

## 14. Urutan pembangunan

0. Siapkan lingkungan: rustup, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, dependensi build Tauri; `git init`.
1. `agentic-core` LLM: provider, stream, errors, breaker, router, slots; uji dengan server palsu dan Qwen.
2. Loop inti: state, tick, advance, reply, dispatch, prompt; uji dengan port palsu.
3. Shell Tauri: jendela, tab, bridge eval, snapshot, ticker, IPC, panel UI.
4. Tool browser, navigasi, tab, visual.
5. Approval, guard, handoff, checkpoint, audit.
6. Memory dan skill.
7. MCP.
8. File, sandbox, net, kode.
9. Desktop, OCR, export, render.
10. Harness, scheduler, delegate, integrasi, hot bookmark.
11. Matrix C01–C31.

## 15. Keputusan tambahan

- **Data:** mulai kosong. AISemut_Agentic tidak membaca data Slancar maupun data agent lain. Semua memory, skill, ledger, MCP, hot bookmark, settings, dan run tersimpan di path XDG milik sendiri. 32 skill bawaan Mochi (`DEFAULT_SKILLS`) ikut dibundel dan ditulis ke folder skill aplikasi saat run dimulai bila belum ada, sama seperti `ensure_default_skills` Mochi.
- **Sumber perilaku:** `src/agent.rs` (macOS) yang menang. Loop agent sederhana di `linux/src/main.rs` (`agent_step`, `agent_exec`) hanya dipakai sebagai contoh pola tab dan webview Tauri, bukan perilaku.
- **Pointer Mochi:** ikut di-clone. Overlay pointer cyan bergerak ke elemen sebelum click, type, hover, dan drag, dengan setting `off`, `on_action`, `always` seperti template pointer di `agent.rs`. Aset JS overlay disuntik ke halaman.
- **Layout Full-Tab:** ikut di-clone. Panel agent bisa tampil di samping atau penuh satu tab, kartu output dipratinjau di panel kanan saat Full-Tab.
- **Integrasi eksternal** (`opencli`, `paperbanana`, `vector_tools`, `fibo`, embeddings untuk dedupe memory): perilaku sama dengan Mochi. Bila program atau API key tersedia, dijalankan sungguhan; bila tidak, tool mengembalikan error jelas berisi apa yang perlu dipasang. Optimizer SVG Rust bawaan `vector_tools` selalu jalan.
- **Kontrol desktop di Wayland:** `desktop_move` dan `desktop_click` absolut lewat portal RemoteDesktop yang dipasangkan dengan sesi ScreenCast. Bila GNOME memblokir sesuatu (misalnya daftar jendela untuk `desktop_focus`), tool mengembalikan error jelas ke model, bukan diam-diam gagal.

## 16. Diserahkan ke builder

- Nama crate dan file internal di dalam setiap modul, asalkan mengikuti tabel bagian 8 dan aturan CLAUDE.md.
- Pilihan crate pendukung kecil (misalnya `eventsource-stream`, `ashpd`, `zbus`, `dirs`), asalkan versinya stabil.
- Gaya visual panel UI mengikuti `ui_agent.html` Mochi.
