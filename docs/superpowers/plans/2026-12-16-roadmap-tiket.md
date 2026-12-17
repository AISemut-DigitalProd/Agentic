# AISemut_Agentic — Roadmap Tiket P01–P10

File ini satu-satunya pintu masuk pekerjaan. Cukup perintahkan: "kerjakan roadmap tiket" atau "kerjakan P03".

**Spec:** `docs/superpowers/specs/2026-12-16-aisemut-agentic-design.md`
**Detail Plan 01:** `docs/superpowers/plans/2026-12-16-plan-01-foundation-llm-loop.md`

## Cara mengerjakan

1. Baca spec di atas dan aturan `~/.claude/CLAUDE.md` sebelum mulai.
2. Kerjakan plan berurutan, P01 sampai P10. Ambil tiket pertama yang statusnya `[ ]` dan semua tiket di kolom "Butuh"-nya sudah `[x]`.
3. Setiap tiket selesai: tes hijau, `scripts/check.sh` hijau, satu commit, lalu ganti `[ ]` menjadi `[x]` di file ini.
4. Tiket yang butuh sudo atau keputusan user (instal paket, izin GNOME, prasyarat matriks): berhenti dan minta user.

Aturan yang berlaku untuk semua tiket: nol komentar, setiap file kode di bawah 200 baris, `scripts/check.sh` hijau, satu commit per tiket, Slancar read-only, API key tidak pernah masuk repo, log, atau audit.

Format ID: `P<nomor plan>-T<nomor tiket>`. Kolom pertama tabel adalah status.

---

## Plan 01 — Fondasi, lapisan LLM, dan loop inti

Tujuan: `agentic-core` bisa bicara ke LLM mana pun ala Mochi dan menjalankan loop ReAct ujung ke ujung dengan port palsu. Langkah TDD lengkap ada di file detail Plan 01, bagian "Task N" sesuai nomor tiket.

| | ID | Tiket | File utama | Bukti selesai | Butuh |
|---|---|---|---|---|---|
| [x] | P01-T1 | Bootstrap workspace dan pemeriksa aturan. User menjalankan `sudo apt install -y build-essential pkg-config libssl-dev curl` dan rustup | `Cargo.toml`, `crates/agentic-core`, `scripts/check.sh` | `git init`, `cargo build` dan `check.sh` hijau | — |
| [x] | P01-T2 | ModelSpec, daftar provider, reasoning effort | `llm/model_spec.rs`, `llm/providers.rs`, `llm/reasoning.rs` | `tests/llm_model_spec.rs`; `Debug` menyensor key | T1 |
| [x] | P01-T3 | Klasifikasi error dan circuit breaker (300/120 dtk) | `llm/error_kind.rs`, `llm/breaker.rs` | `tests/llm_errors.rs` | T2 |
| [x] | P01-T4 | Urutan percobaan dan routing model | `llm/switch_mode.rs`, `llm/attempt_order.rs`, `llm/route.rs` | `tests/llm_routing.rs` | T3 |
| [x] | P01-T5 | Payload, akumulator SSE, parser tool call | `llm/payload.rs`, `llm/sse_accumulator.rs`, `llm/tool_call_parse.rs` | `tests/llm_sse.rs`; argumen terpecah tersambung | T2 |
| [x] | P01-T6 | Transport HTTP, slot endpoint, klien failover | `llm/transport.rs`, `llm/endpoint_slots.rs`, `llm/client.rs`, `llm/failover.rs` | `tests/llm_client.rs`; 401 failover, key tidak bocor | T4, T5 |
| [x] | P01-T7 | Probe kapabilitas dan uji live Qwen kroombox | `llm/capabilities.rs` | `tests/live_qwen.rs` lolos dengan `AGENTIC_API_KEY` | T6 |
| [x] | P01-T8 | `extract_json`, tool call ke aksi, label read-only | `agent/extract_json.rs`, `tools/action_mapping.rs`, `tools/read_only.rs` | `tests/agent_parsing.rs` | T1 |
| [x] | P01-T9 | State agent, port, observasi | `agent/state.rs`, `agent/ports.rs`, `agent/observation.rs` | `tests/agent_state.rs` | T8 |
| [x] | P01-T10 | Penanganan balasan model (nudge JSON, backoff 2/4/8) | `agent/reply_handler.rs`, `agent/text_reply.rs`, `agent/model_error.rs` | `tests/agent_reply.rs` | T9 |
| [x] | P01-T11 | Tick, dispatch, advance, loop ujung ke ujung; watchdog tidak menembak saat LLM berjalan (celah 11) | `agent/runtime.rs`, `agent/tick.rs`, `agent/dispatch.rs`, `agent/advance.rs` | `tests/agent_loop.rs` plan → navigate → done | T6, T10 |

## Plan 02 — Shell Tauri dan jembatan halaman

Tujuan: aplikasi terbuka dengan tab browser dan panel agent, loop dari Plan 01 tersambung ke webview sungguhan.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P02-T1 | Kerangka Tauri | crate `app`, `tauri.conf.json`, fitur multi-webview, satu jendela: tab strip, area halaman, panel agent. User memasang `libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev` | `linux/src/main.rs` (pola saja) | `cargo build -p app` sukses, jendela terbuka | P01 |
| [x] | P02-T2 | Settings, path XDG, secrets | modul `settings`: `~/.config/aisemut-agentic`, `~/.local/share/aisemut-agentic`, file secrets 0600, env `AGENTIC_API_KEY`, default provider custom kroombox | `settings.rs` | tes: permission 0600, key tidak ada di `settings.json`, `Debug` tersensor | P01 |
| [x] | P02-T3 | Registri tab | `TabRegistry` murni di core plus implementasi webview anak: buat, pindah, tutup, aktif | `linux/src/tabs.rs` (pola) | unit test registri; buka 3 tab, tutup 1, aktif benar | T1 |
| [x] | P02-T4 | `bridge::eval` dan `BrowserPort` | `with_webview` → `evaluate_javascript` → `async fn eval(js) -> Result<Value>` dengan timeout | `evaluateJavaScript` di `agent.rs` | self-test: `eval("1+1") == 2`, error JS jadi `Err` | T3 |
| [x] | P02-T5 | `CONTEXT_JS` dan `bridge::snapshot` | port `agent.rs:267` ke `app/assets/js/` dipecah per fungsi: 120 elemen, `data-agentic-ref`, shadow DOM kedalaman 4, redaksi, 6 canvas, teks 2400, fingerprint, `<untrusted_page>` | `agent.rs:267` | self-test fixture HTML: ref ada, password `[REDACTED]` (C13), fingerprint stabil | T4 |
| [x] | P02-T6 | Ticker, IPC, `AgentUi` | ticker 500/100 ms, perintah `agentChat`, `agentAllow`, `agentAlways`, `agentDeny`, `agentStop`, `agentPauseToggle`; event `agentLog`, `agentStatus`, `agentStream`, `agentHydrate`; `advance` memakai snapshot | `agent_tick`, `ui_agent.html` | log dan stream muncul di panel saat chat ke Qwen | T5 |
| [x] | P02-T7 | Panel UI | port `ui_agent.html` dipecah HTML/CSS/JS: log, stream, blok reasoning terpisah, kartu approval, layout samping dan Full-Tab, kerangka panel output | `src/ui_agent.html` | tampilan setara Mochi; Full-Tab bisa dibuka-tutup | T6 |
| [x] | P02-T8 | Smoke ujung ke ujung | `navigate` dan `done` minimal di dispatcher, run nyata ke Qwen | — | "buka example.com" berhasil live (cikal C01) | T7 |

## Plan 03 — Tool browser dan 91 skema

Tujuan: semua tool interaksi halaman, navigasi, tab, visual, rencana, dan kontrol run berjalan, dengan pointer cyan.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P03-T1 | `tools::schema` | 91 skema dipecah per kategori, teks verbatim, "Slancar" → "AISemut_Agentic" | `agent_tools.rs` `openai_tools()` | tes: tepat 91, nama unik, `every_tool_maps_to_a_legacy_action` | P02 |
| [x] | P03-T2 | Template aksi JS dan pointer | `ACTION_TPL` per aksi; overlay pointer `off`/`on_action`/`always`, reduced-motion | `agent.rs:365`, template pointer | self-test JS tiap aksi di 3 mode | T1 |
| [x] | P03-T3 | Interaksi halaman | `click`, `dblclick`, `click_xy`, `hover`, `drag`, `type`, `press`, `shortcut`, `select`, `check`, `scroll`, `batch`, `eval_js`; nama tombol langsung (`enter`, `tab`, `escape`, panah, huruf, modifier) → `press` | `execute_agent_action` | fixture C03–C09 lolos di app | T2 |
| [x] | P03-T4 | Upload dan dialog | `bridge::upload` untuk `upload_file`, `bridge::dialog` untuk `handle_dialog` (alert/confirm/prompt) | `agent.rs` | fixture: file terpasang, dialog dijawab | T3 |
| [x] | P03-T5 | Navigasi dan tab | `navigate` (gerbang http/https, tolak `javascript:`/`file:`), `back`, `open_tab`, `switch_tab`, `close_tab`, `list_tabs`, `wait_for`, `wait_selector`; mention `@tab N` dan `@all` dengan budget | `agent.rs` | tes gerbang URL; fixture C01, C11 | T3 |
| [x] | P03-T6 | Visual | `inspect_visual`, `screenshot` (snapshot WebKitGTK JPEG), `recall_observation`; routing vision; tanpa vision jatuh ke teks | `agent.rs`, `route_models` | tes routing; fixture canvas + `click_xy` (C17 tanpa OCR) | T3 |
| [x] | P03-T7 | Rencana dan kontrol run | `plan`, `milestone_update`, `todo`, `assert`, `need_continuation`, `ask_user`, `done`; alias `note`, `inspect_page`, `browser_diagnostics` | `agent.rs` | fixture C10 (form + assert); `ask_user` pause dan resume | T3 |

## Plan 04 — Approval, guard, handoff, checkpoint, konteks, prompt

Tujuan: semua rem keselamatan dan daya tahan run Mochi aktif, plus perbaikan celah 1, 2, 7, 8, 10.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P04-T1 | `approval::risk` | level Read/Write/External, host sensitif; `schedule` dan `delegate_task` bukan read-only (celah 8) | `approvals.rs`, `agent_consent_risk` | unit test per tool dan host | P03 |
| [x] | P04-T2 | `approval::gate` dan audit | `allow_once` → `allow_all`/auto-allow (default off) → `need`; Allow/Always/Deny; Always ditolak untuk python/rust; kedaluwarsa saat tab/URL berubah; `audit.jsonl` dipotong 1 MiB | `agent_allow_pending`, `agent_deny_pending` | fixture C12, C31; audit tanpa secret | T1 |
| [x] | P04-T3 | Guard stagnasi dan retry | `StagnationGuard` 2× SwitchStrategy + ANTI-LOOP, 3× PauseForUser; `RetryBudget` 2/aksi 6/run, backoff 400→3200 ms | `StagnationGuard`, `RetryBudget` | fixture C14 | P03 |
| [x] | P04-T4 | Verify gate | tolak `done` bila milestone belum selesai atau perubahan belum diverifikasi, nag sekali | gate `done` | unit test | T3 |
| [x] | P04-T5 | `context::hygiene` | `prune_visual_context(4)`, `compact_page_observations(1)` stub `obs#N`, `compress_history(10)` di atas 14 pesan, `near_token_limit` 26.000 | `context.rs` | unit test tiap fungsi | P03 |
| [x] | P04-T6 | Prompt | `prompt::system` aset `.md` verbatim (SYSTEM, PYTHON, VERIFY, CODING_ANIMATION, STANDARDS); `prompt::dynamic` milestone ✓●✕○, runtime state, `isNearLimit` | `SYSTEM_PROMPT` `agent.rs:172`, `build_dynamic_system_prompt` | snapshot test prompt | T5 |
| [x] | P04-T7 | Handoff dan checkpoint | handoff soft limit 40, `need_continuation`, error konteks/model → `[system, handoff]`; `RunCheckpoint` ke `agent-runs/run-*.json`; resume setelah restart; cancel membersihkan state; `agent_chat` memanggil `new_run_file` (celah 10) | `HandoffState`, `RunCheckpoint` | fixture C15, C16 | T6 |
| [x] | P04-T8 | Fence dan detektor injeksi | `fence_untrusted_content` selalu escape (celah 2); detektor aktif, peringatan ke model dan tanda di UI tanpa blokir (celah 1) | detektor Mochi | korpus 5 payload injeksi | P03 |
| [x] | P04-T9 | Token usage | `token_stats` termasuk panggilan streaming (celah 7) | `token_stats.rs` | tes: usage SSE tercatat | P01 |
| [x] | P04-T10 | Keputusan `chat_via_node` | evaluasi relay LAN `ai.rs:154`; bila bukan bagian agent, dicatat sebagai non-goal di spec | `ai.rs:154` | keputusan tertulis | — |

## Plan 05 — Memory dan skill

Tujuan: memory dan skill Mochi lengkap, data hanya dari folder milik aplikasi, celah 3 dan 9 ditutup.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P05-T1 | Store memory | `USER.md` 2000, `MEMORY.md` 4000, format bullet; `remember` otomatis; hapus/ganti lewat approval (celah 9) | `agent_memory.rs` | fixture C20 add/read/dedupe/replace | P04 |
| [x] | P05-T2 | Tool memory | `memory`, `memory_search`, `session_search` (cari di file run) | `agent_memory.rs` | unit test pencarian | T1 |
| [x] | P05-T3 | `net::fetch` aman SSRF | hanya IP publik, pinning resolve, 5 redirect, 2 MiB. Ditarik maju dari Plan 07 karena dipakai `install_skill` | `agent_extra_tools.rs` | tes: IP privat, redirect ke privat, ukuran ditolak | P01 |
| [x] | P05-T4 | Discovery dan ranking skill | hanya `~/.local/share/aisemut-agentic/skills`; frontmatter 4 KB; skor +50/+12/+6/+5/+3/+2/+1/+4/−3 | `agent.rs:2666` | tes: folder agent lain tidak disentuh; urutan skor | P04 |
| [x] | P05-T5 | Tool skill | `list_skills`, `search_skills`, `use_skill` (isi di-fence), `create_skill`, `delete_skill`; alias `draft_skill`, `commit_skill` | `agent.rs` | fixture C19 | T4 |
| [x] | P05-T6 | Ledger | `skill_ledger.json`, `learn_skill`, `skill_stats`; `evolve_skill` dan `patch_skill` lewat approval (celah 9) | `skill_ledger.rs` | unit test ledger | T5 |
| [x] | P05-T7 | `install_skill` | unduh lewat `net::fetch` (celah 3), pasang ke folder aplikasi | `agent.rs` | tes: URL privat ditolak | T3, T5 |
| [x] | P05-T8 | Dedupe embeddings | embeddings untuk dedupe memory bila API tersedia, error jelas bila tidak | `agent_memory.rs` | tes jalur tanpa key | T1 |

## Plan 06 — MCP

Tujuan: MCP stdio dan HTTP penuh, hanya dari `mcp.json` milik aplikasi, celah 4 dan 5 ditutup.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P06-T1 | Config | `mcp.json` di config dir; `install_mcp`, `remove_mcp`; tidak membaca config agent lain | `mcp.rs` | unit test baca/tulis | P04 |
| [x] | P06-T2 | Transport stdio | protokol `2024-11-05`, satu proses persisten per server (celah 4), restart bila mati | `mcp.rs` | tes dengan server MCP palsu: 2 panggilan, 1 PID | T1 |
| [x] | P06-T3 | Transport HTTP | streamable HTTP, `initialize`, simpan session id (celah 5) | `mcp.rs` | tes wiremock: header session id terkirim | T1 |
| [x] | P06-T4 | OAuth | OAuth 2.1 PKCE dan DCR, token di secrets 0600 | `mcp.rs` | tes alur dengan server palsu | T3 |
| [x] | P06-T5 | Tool MCP | `list_mcp`, `mcp_tools`, `mcp`, `mcp_resource`, `mcp_prompt`; gerbang External; hasil di-fence | `mcp.rs`, `agent_tools.rs` | fixture C18 | T2, T3 |
| [x] | P06-T6 | Sampling | `sampling/createMessage` dilayani lewat `llm::router` | `mcp.rs` | tes server palsu meminta sampling | T5 |
| [x] | P06-T7 | `webmcp` | polyfill `navigator.modelContext` di halaman dan validasi argumen | `userscripts.rs:1853`, `toolbus.rs:213` | tes validasi tipe, enum, nested | T5 |

## Plan 07 — File, sandbox, web, kode

Tujuan: agent bisa bekerja dengan file lokal, web, dan menjalankan kode di sandbox Linux.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P07-T1 | Jail file | workspace dan `allowed_roots`; `read_file`, `write_file`, `patch_file`, `list_dir`, `search_files`, `find_files`, `list_workspace_files`, `read_file_preview` | `agent_extra_tools.rs` | tes: `../` dan symlink keluar root ditolak | P04 |
| [x] | P07-T2 | `organize_files` | pindah/rename tanpa hapus, lewat approval | `agent_extra_tools.rs` | fixture C27 bagian file | T1 |
| [x] | P07-T3 | Web | `net::search` DuckDuckGo dan `unwrap_ddg_url`, `net::extract` `html_to_text`; `web_search`, `web_extract`, `background_browse` | `web_search`, `web_extract` | fixture C02; link tidak ganda | P05-T3 |
| [x] | P07-T4 | Sandbox | `agentic-linux`: `bwrap` default, Docker `--network none`, 512 MB, 1 CPU, timeout 1–120 dtk | `sandbox-exec` | tes: jaringan tertutup, timeout memotong | P01 |
| [x] | P07-T5 | Tool kode | `run_code`, `execute_python` (dengan pyhelpers milik aplikasi), `execute_rust` lewat `cargo` di sandbox; approval, Always ditolak | `agent.rs` | tes hello world python dan rust | T4 |

## Plan 08 — Desktop, OCR, export, render, panel output

Tujuan: semua fitur khusus macOS punya padanan Linux di GNOME Wayland.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P08-T1 | Sesi RemoteDesktop | portal RemoteDesktop + ScreenCast lewat `ashpd`, token restore disimpan | CGEvent | izin GNOME diminta sekali, tetap setelah restart | P04 |
| [x] | P08-T2 | Input desktop | `desktop_move`, `desktop_click`, `desktop_type`, `desktop_key`, `desktop_scroll` | CGEvent | uji live: kursor bergerak, teks terketik di gedit | T1 |
| [x] | P08-T3 | Fokus dan buka app | `desktop_focus` (error jelas bila GNOME menolak), `open_app` `gio launch`, `open_path` `xdg-open` | `agent.rs` | fixture C27 bagian buka app | T1 |
| [x] | P08-T4 | Screenshot dan OCR | portal Screenshot, `screen_text` lewat `tesseract`; fallback OCR untuk model tanpa vision | Apple Vision | uji: teks layar terbaca; C17 lengkap, C26 jalur fallback | T1 |
| [x] | P08-T5 | Export | `export_pdf` print operation WebKitGTK, `export_image` snapshot, alias `export_download` | `agent.rs` | file PDF dan PNG terbentuk | P03 |
| [x] | P08-T6 | Render dan panel output | `render_html`, `render_openui`; kartu output di panel kanan saat Full-Tab | `agent.rs`, `ui_agent.html` | render tampil di panel | P02-T7 |

## Plan 09 — Harness, scheduler, delegate, integrasi

Tujuan: semua fitur orkestrasi dan integrasi Mochi, celah 6 ditutup.

| | ID | Tiket | Cakupan | Sumber Mochi | Bukti selesai | Butuh |
|---|---|---|---|---|---|---|
| [x] | P09-T1 | Harness | preflight maks 560, lesson library maks 60, `reflect_contrast` di `done`, `judge_deliverable` untuk HTML | `harness.rs` | unit test batas dan overlay prompt | P04 |
| [x] | P09-T2 | Scheduler | job berulang, `daily:HH:MM` menghormati jam, ID unik (celah 6); tool `schedule` | `scheduler.rs` | tes dengan `ClockPort` palsu | P04 |
| [x] | P09-T3 | Delegate | `delegate_task` sub-agent terisolasi, maks 2 bersamaan, peran researcher/coder/analyst/reviewer; antre di slot Qwen | `delegate_task` | tes: agent ke-3 menunggu | P04 |
| [x] | P09-T4 | Hot bookmark dan AI tab | `hot_bookmark_add`, `hot_bookmark_categories`, `read_ai_tab` | `agent.rs` | unit test penyimpanan | P02 |
| [x] | P09-T5 | `vector_tools` | optimizer SVG Rust bawaan selalu jalan; tool eksternal hanya bila terdeteksi | vector tests Mochi | fixture C23 | P07 |
| [x] | P09-T6 | `fibo` | skema JSON-native, URL gambar hanya saat provider sukses | fibo tests Mochi | fixture C22 jalur tanpa key | P05-T3 |
| [x] | P09-T7 | `opencli`, `paperbanana` | jalan bila program ada, error jelas bila tidak | `agent.rs` | tes jalur tidak terpasang | P07 |

## Plan 10 — Matriks live C01–C31

Tujuan: semua 31 kasus lolos secara live di aplikasi sungguhan.

| | ID | Tiket | Cakupan | Bukti selesai | Butuh |
|---|---|---|---|---|---|
| [x] | P10-T1 | Salin matriks | `docs/test-matrix.md` dengan adaptasi Linux, halaman fixture lokal | dokumen ada | P09 |
| [x] | P10-T2 | Skill bawaan Mochi | port 32 `DEFAULT_SKILLS` (`agent.rs:1108`) verbatim ke aset `.md`, "Slancar" → "AISemut_Agentic"; ditulis ke folder skill aplikasi saat start bila belum ada (`ensure_default_skills`). Menggantikan rencana `install_skill` untuk C21, C25, C28, C29, C30 | tes: 32 skill tertulis, file yang sudah ada tidak ditimpa, nama di system prompt semua ada | T1 |
| [x] | P10-T3 | Bantu vision untuk model teks | analisis gambar di Rust: region warna dan bentuk dengan titik tengah koordinat `click_xy`, teks OCR ditempel ke region, peta grid warna kasar; otomatis menyertai `inspect_visual`/`screenshot` tanpa vision, plus tool `describe_image`. Fitur baru di luar Mochi, disetujui user 2026-12-17 | tes: lingkaran merah berisi "GO" terdeteksi dengan titik tengah benar | T1 |
| [ ] | P10-T4 | Prasyarat | key FIBO (C22, boleh jalur tanpa key), padanan "in IDE" untuk C28; C26 diuji di jalur fallback P10-T3 bila tidak ada model vision | daftar prasyarat tercentang | T2, T3 |
| [ ] | P10-T5 | Live C01–C20 | jalankan di app dengan Qwen, simpan bukti (log run, screenshot) | 20 kasus lolos | T3 |
| [ ] | P10-T6 | Live C21–C31 | jalankan dengan prasyarat | 11 kasus lolos | T4 |
| [ ] | P10-T7 | Perbaikan dan review akhir | perbaiki yang gagal, review seluruh branch | 31/31 lolos, review bersih | T5, T6 |

---

## Peta kasus matriks ke tiket

| Kasus | Tiket utama |
|---|---|---|
| C01 | P02-T8, P03-T5 |
| C02 | P07-T3 |
| C03–C09 | P03-T2, P03-T3 |
| C10 | P03-T7 |
| C11 | P03-T5 |
| C12 | P04-T2 |
| C13 | P02-T5 |
| C14 | P04-T3 |
| C15, C16 | P04-T7 |
| C17 | P03-T6, P08-T4, P10-T3 |
| C18 | P06-T5 |
| C19 | P05-T5, P04-T8 |
| C20 | P05-T1 |
| C21, C25, C28, C29, C30 | P10-T2, P10-T4 |
| C22 | P09-T6 |
| C23 | P09-T5 |
| C24 | P07-T3 |
| C26 | P03-T6, P08-T4, P10-T3 |
| C27 | P07-T2, P08-T3 |
| C31 | P04-T2 |

## Peta celah ke tiket

| Celah | Tiket |
|---|---|---|
| 1 injeksi, 2 fence | P04-T8 |
| 3 install_skill SSRF | P05-T7 |
| 4 MCP stdio persisten | P06-T2 |
| 5 MCP HTTP session | P06-T3 |
| 6 scheduler | P09-T2 |
| 7 token streaming | P04-T9 |
| 8 label risiko | P04-T1 |
| 9 approval memory/skill | P05-T1, P05-T6 |
| 10 new_run_file | P04-T7 |
| 11 watchdog in-flight | P01-T11 |
