# Plan 03 — Tool Browser dan 91 Skema

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Model menerima 91 skema tool Mochi (verbatim, "Slancar" → "AISemut_Agentic"), dan semua tool interaksi halaman, upload, dialog, navigasi, tab, visual, rencana, serta kontrol run benar-benar dijalankan di webview WebKitGTK, dengan pointer cyan yang bergerak ke elemen sebelum aksi.

**Architecture:** Skema dan semua logika yang tidak butuh jendela ada di `agentic-core`: `tools::schema` (91 skema per kategori), `agent::milestones`, `agent::question`, `agent::builtin` (plan, milestone_update, todo, note, ask_user, done, need_continuation, wait_for, recall_observation), `context::mentions` (`@tab N`, `@all`, merge ber-budget), `agent::page_guards` (antrean dialog dan upload, kedaluwarsa 45 dtk). `app` menjalankan aksi yang butuh halaman: template `ACTION_TPL` dipecah per fungsi di `app/assets/js/actions/`, dirangkai lewat `concat!` seperti `CONTEXT_JS`; eksekutor dipecah per kategori di `app/src/agent_host/actions/`. Aksi halaman berjalan asinkron: eksekutor mengembalikan `ActionOutcome::Async`, task `tokio` menjalankan JS, lalu mengirim `CompletionEvent::Observation` lewat kanal yang sekarang benar-benar disambung (di Plan 02 pengirimnya dibuang).

**Tech Stack:** Rust 2024, `tauri` 2 (`unstable`), `webkit2gtk` 3.1 (`v2_40`: `call_async_javascript_function`, `snapshot`, `connect_script_dialog`, `connect_run_file_chooser`), `gtk` (dialog konfirmasi upload, versi sama dengan yang ditarik `webkit2gtk`, cek `cargo tree -i gtk`), `gdk-pixbuf` (PNG/JPEG dari `cairo::ImageSurface`), `base64` 0.22.

**Spec:** `docs/superpowers/specs/2026-12-16-aisemut-agentic-design.md` (bagian 8.1 `tools::schema`, 8.3 `bridge::dialog`, `bridge::upload`, 8.4, 9, 10, 15 pointer)

**Sumber Mochi (read-only):** `Slancar/crates/slancar-core/src/agent_tools.rs` (`openai_tools()` baris 172–1005, tes 1007–1137), `Slancar/src/agent.rs` (`ACTION_TPL` 365–727, `action_js_with_mode` 735, `is_web_url` 745, `assert_js` 751, `execute_agent_action` 5475: `note` 5605, `need_continuation` 5627, `done` 5640, `navigate` 5767, `back` 5796, `wait_selector` 5803, aksi JS 5829–5910, `list_tabs` 5912, `screenshot` 6606, `open_tab` 6684, `switch_tab` 6711, `close_tab` 6723, `inspect_visual` 6748, `plan` 6831, `milestone_update` 6868, `assert` 6907, `ask_user` 7030, `inspect_page` 7681, `browser_diagnostics` 7709, `todo` 7756, `upload_file` 7798, `handle_dialog` 7835, `wait_for` 8471, `recall_observation` 8476, `other` 8488, penggabungan pesan tool 8494–8530, mention 4246–4375, event dialog 4549), `Slancar/src/webview.rs` (dialog dan open panel 412–515, antrean 744–790), `Slancar/src/mochi_question.rs`, `Slancar/crates/slancar-core/src/context.rs` (`SNAPSHOT_JS` 13, `parse_mentions` 90, `merge` 127), `Slancar/crates/slancar-core/src/agent_state.rs` (`MilestoneStatus`, `ObservationStore` 757), `Slancar/crates/slancar-core/src/settings.rs` (`normalize_agent_pointer_mode` 846).

## Global Constraints

- Semua aturan Plan 01 dan 02 tetap berlaku: nol komentar (Rust, JS, CSS, HTML, JSON, TOML, Markdown), file kode di bawah 200 baris, tanpa magic number, tanpa dead code atau debug output, `scripts/check.sh` hijau, satu commit per tiket, centang tiket di roadmap.
- Teks skema, log, observasi, dan pesan ke model disalin verbatim dari Mochi, termasuk bahasa campuran Indonesia/Inggris (`Hasil aksi {name}: {snippet}`, `switch_tab index {n} tidak valid`, `Todo masih kosong.`, `VERIFY GATE` tetap milik P04). Satu-satunya penggantian teks: `Slancar` → `AISemut_Agentic`, `data-slancar-ref` → `data-agentic-ref`, `__slancar_pointer_host` → `__agentic_pointer_host`, `window.__slancarDiag` → `window.__agenticDiag`.
- Label pointer: `Mochi` (verbatim, karena pointer ikut di-clone di spec bagian 15). Bila user ingin label lain, cukup ganti konstanta `POINTER_LABEL`.
- Nilai Mochi: tunggu sesudah aksi JS `batch` `min(n·delay + 700, 15000)` dengan `n ≤ 10`, `delay_ms` default 350 dijepit 80–3000; `eval_js`/`hover`/`scroll` 600 ms; `drag` 1200 ms; lainnya 1100 ms; `navigate` 2500; `back` 2000; `open_tab` 1800; `switch_tab` 800; `close_tab` 500; `wait_selector` `ms` default 8000 + 600; `wait_for` `ms` default 1200 dijepit 200–8000; `screenshot` 1500; `inspect_visual` 2000; `assert` 1200; `other` 600. Snippet hasil aksi dipotong 1200 karakter, hasil `eval_js` 2000, teks alert/confirm 500, event dialog maks 32, antrean dialog dan upload kedaluwarsa 45 dtk, `recall_observation` 6000 karakter, `note` 280 karakter dan scratchpad maks 16.
- Aksi gagal (snippet `js error`, diawali `error`, berisi `not found` atau `overlay`) ditandai `failed: true` di observasi internal. Retry dan stagnasi disambung di P04-T3; gerbang approval (`agent_consent_risk`) disambung di P04-T2. Di plan ini hook-nya berupa fungsi no-op bernama, bukan komentar TODO: `fn consent(&self, _risk: Risk, _tool: &str, _host: &str) -> bool { true }` di eksekutor app, dengan `enum Risk { Read, Write, External }` di `agentic-core::tools::risk` yang dipakai P04-T1.
- Satu pesan `role:tool` per tool call (spec bagian 10). Bila observasi membawa gambar, teks masuk ke pesan `tool`, gambar masuk ke pesan `user` sesudahnya, sama seperti penggabungan pesan Mochi 8494–8530.
- `navigate`, `open_tab` hanya http/https (`is_web_url` yang sudah ada); `javascript:`, `file:`, `data:` ditolak dengan log `URL rejected (http/https only).` (navigate) atau `URL rejected` (open_tab).

## Review Focus

1. **Eval yang mengembalikan Promise** (`batch`, `wait_selector`): `evaluate_javascript` WebKitGTK tidak menunggu Promise. Clone memakai `call_async_javascript_function` dengan batas waktu `wait_ms + 600`, sehingga hasil `found`/`timeout` dan rangkuman batch benar-benar kembali ke model (Mochi hanya mencatatnya ke debug log). Diuji di Task 3 (self-test `batch_returns_joined_results`, `wait_selector_reports_found`).
2. **Halaman berpindah saat aksi JS berjalan** (klik submit memicu navigasi): eval gagal dengan error konteks hancur; observasi menjadi `js error`, run tetap lanjut, tidak macet di `awaiting_completion`. Diuji di Task 3 (`navigation_during_click_completes`).
3. **Tab ditutup atau kosong saat completion datang**: completion tetap terkirim dengan teks error, `awaiting_completion` dilepas. Diuji di Task 3 (unit core `completion_after_stop_is_ignored` dan self-test).
4. **Dialog di halaman yang bukan tab agent**: hanya tab aktif saat run berjalan yang dicegat; tab lain mendapat perilaku default WebKitGTK. Diuji di Task 4.
5. **`ask_user` di tengah batch tool call**: sisa tool call di antrean dijawab `Skipped while awaiting the user's answer. Reconsider after the reply.` agar urutan pesan valid untuk API OpenAI. Diuji di Task 7.
6. **Mention ke tab yang tidak ada** (`@tab 9` dengan 2 tab): tidak ada konteks tambahan, run tetap mulai, tidak menunggu `collecting` selamanya. Diuji di Task 5.

---

### Task 1: `tools::schema` (P03-T1)

**Files:**
- Create: `crates/agentic-core/src/tools/schema/mod.rs`, `schema/builder.rs`, `schema/planning.rs`, `schema/page.rs`, `schema/navigation.rs`, `schema/visual.rs`, `schema/render.rs`, `schema/integrations.rs`, `schema/desktop.rs`, `schema/memory.rs`, `schema/web.rs`, `schema/files.rs`, `schema/code.rs`, `schema/orchestration.rs`, `schema/skills.rs`, `schema/mcp.rs`, `schema/run_control.rs`, `crates/agentic-core/tests/fixtures/mochi_openai_tools.json`
- Modify: `crates/agentic-core/src/tools/mod.rs`, `app/src/agent_host/models.rs` (pakai `openai_tools()`), `app/src/agent_host/mod.rs`
- Delete: `app/src/agent_host/minimal_tools.rs` dan tes `minimal_tools_expose_navigate_and_done` di `app/tests/executor.rs`
- Test: `crates/agentic-core/tests/tool_schema.rs`

**Interfaces:**
- Produces:
  - `pub fn openai_tools() -> Vec<Value>` — 91 tool dalam urutan Mochi persis. `mod.rs` merangkai potongan kategori sesuai urutan Mochi; kategori yang di Mochi terselip (mis. `hot_bookmark_*` di antara `eval_js` dan `navigate`) tetap ditempatkan di posisi Mochi lewat fungsi kecil per kelompok, bukan sorting.
  - `pub(super) fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value` di `builder.rs` (bentuk sama dengan Mochi baris 7, `additionalProperties: true`).
  - `pub const TOOL_COUNT: usize = 91;`
  - `pub const PRODUCT_NAME: &str = "AISemut_Agentic";`

- [ ] **Step 1: Buat golden file dari Mochi.** Di scratchpad, buat crate sekali pakai `mochi-tools-dump` yang bergantung pada `slancar-core` lewat path (hanya dibaca, `CARGO_TARGET_DIR` di scratchpad agar repo Slancar tidak tersentuh). `main` mencetak `serde_json::to_string_pretty(&openai_tools())` dengan `Slancar` diganti `AISemut_Agentic`. Simpan ke `crates/agentic-core/tests/fixtures/mochi_openai_tools.json`. Pastikan `git -C ../Slancar status --short` tetap kosong. Bila `slancar-core` tidak bisa dibangun di Linux, salin teks secara manual dari `agent_tools.rs` dan catat di pesan commit bahwa golden file dibuat manual.

- [ ] **Step 2: Tulis tes yang gagal**

```rust
use std::collections::HashSet;

use agentic_core::tools::{TOOL_COUNT, is_read_only, openai_tools, tool_call_to_action};
use serde_json::{Value, json};

const GOLDEN: &str = include_str!("fixtures/mochi_openai_tools.json");
const VALID_TYPES: [&str; 6] = ["string", "number", "integer", "boolean", "array", "object"];

#[test]
fn exactly_ninety_one_tools_match_mochi_verbatim() {
    let golden: Vec<Value> = serde_json::from_str(GOLDEN).unwrap();
    let tools = openai_tools();
    assert_eq!(tools.len(), TOOL_COUNT);
    assert_eq!(tools, golden);
}

#[test]
fn tool_names_are_unique_and_never_mention_slancar() {
    let mut names = HashSet::new();
    for tool in openai_tools() {
        let name = tool["function"]["name"].as_str().unwrap().to_string();
        assert!(names.insert(name.clone()), "duplicate tool: {name}");
        assert!(!tool.to_string().contains("Slancar"), "{name} still says Slancar");
    }
}

#[test]
fn every_tool_schema_is_model_ready() { /* port verbatim tes Mochi baris 196–243 memakai VALID_TYPES */ }

#[test]
fn every_tool_maps_to_a_legacy_action() {
    for tool in openai_tools() {
        let name = tool["function"]["name"].as_str().unwrap();
        let action = tool_call_to_action(name, &json!({}));
        assert!(!action["action"].as_str().unwrap_or_default().is_empty(), "{name}");
    }
}

#[test]
fn openui_and_opencli_keep_their_arguments() { /* port tes Mochi baris 158–178 */ }
```

- [ ] **Step 3: Run** `cargo test -p agentic-core --test tool_schema` → gagal kompilasi.
- [ ] **Step 4: Implementasi.** Salin isi tiap `tool(...)` dari Mochi ke file kategorinya (urutan dan teks persis). Pisahkan file bila mendekati 200 baris (mis. `files.rs` menjadi `files.rs` dan `files_workspace.rs`). Ganti `minimal_tools()` dengan `openai_tools()` di `chat_request_template`.
- [ ] **Step 5: Verifikasi** — test PASS; `cargo run -p app -- --self-test` tetap hijau; `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(tools): add the 91 mochi tool schemas split by category`

---

### Task 2: Template aksi JS dan pointer (P03-T2)

**Files:**
- Create: `app/assets/js/actions/pick.js`, `actions/pointer.js`, `actions/surface.js`, `actions/mouse.js`, `actions/set_value.js`, `actions/shortcut.js`, `actions/run_page.js` (navigate, back, scroll, wait_for, wait_selector, click_xy, drag), `actions/run_input.js` (shortcut, eval_js, type/press tanpa target), `actions/run_element.js` (hover, click, dblclick, type, select, check, press), `actions/batch.js`, `actions/main.js`, `app/src/bridge/action_js.rs`, `crates/agentic-core/src/settings/pointer_mode.rs`, `app/ui/selftest/actions.html`, `app/ui/selftest/actions.js`, `app/src/selftest/action_cases.rs`
- Modify: `app/src/bridge/mod.rs`, `crates/agentic-core/src/settings/mod.rs`, `app/src/selftest/mod.rs`
- Test: `app/tests/action_js.rs`, `crates/agentic-core/tests/settings_store.rs` (tambah kasus mode pointer)

**Interfaces:**
- Produces:
  - `pub fn normalize_pointer_mode(raw: &str) -> &'static str` — `always`/`off` (case-insensitive, di-trim), selain itu `on_action`.
  - `pub const ACTION_TPL: &str` — `concat!("(function(root){", include_str!(...) ..., "})(__ACTION__)")`; token `__POINTER_MODE__` dan `__ACTION__` sama dengan Mochi.
  - `pub fn action_js(action: &Value, pointer_mode: &str) -> String` — mengganti kedua token; payload memakai `action.to_string()`.
  - `pub const JS_ACTIONS: [&str; 13] = ["click","dblclick","click_xy","hover","drag","type","scroll","press","shortcut","select","check","batch","eval_js"];`
- Isi JS adalah `ACTION_TPL` Mochi baris 365–727 dipecah per fungsi tanpa mengubah perilaku, kecuali tiga penggantian nama di Global Constraints dan satu baris komentar Mochi (`// Try clicking the center anyway...`) yang dibuang.

- [ ] **Step 1: Tulis tes yang gagal** (`app/tests/action_js.rs`, tanpa WebKit)

```rust
#[test]
fn action_js_injects_normalized_mode_and_payload() {
    let action = json!({"action": "click", "selector": "#go"});
    for (mode, expected) in [("always", "always"), ("OFF", "off"), ("on_action", "on_action"), ("bogus", "on_action")] {
        let js = action_js(&action, mode);
        assert!(js.contains(&format!("var pointerMode = '{expected}';")));
        assert!(js.contains("prefers-reduced-motion: reduce"));
        assert!(js.contains("\"#go\""));
        assert!(!js.contains("__ACTION__") && !js.contains("__POINTER_MODE__"));
    }
}

#[test]
fn template_keeps_mochi_pointer_tokens() {
    for token in ["#22d3ee", "pointer(cx, cy, true)", "pointer(hx, hy, false)", "pointerOn(el, false)",
                  "pointer(x1, y1, false)", "pointer(x2, y2, true)", "pointer-events:none", "Mochi",
                  "__agentic_pointer_host", "data-agentic-ref"] {
        assert!(ACTION_TPL.contains(token), "missing {token}");
    }
    assert!(!ACTION_TPL.contains("slancar"));
}
```

- [ ] **Step 2: Tulis self-test WebKit yang gagal** (`action_cases.rs`). Fixture `actions.html` berisi tombol yang menambah counter, input teks, `contenteditable`, `<select>`, checkbox, menu hover (`mouseover` menyalakan kelas), dua kotak drag (`pointerdown`/`pointerup` mencatat koordinat), halaman tinggi 3000 px, canvas yang mencatat klik koordinat, dan form yang mencatat `keydown`. Untuk setiap mode `off`, `on_action`, `always`, jalankan setiap aksi di `JS_ACTIONS` lalu periksa efek DOM-nya dan pointer:
  - `off`: `document.querySelector('#__agentic_pointer_host')` null.
  - `on_action`: host ada setelah aksi; setelah 2700 ms opacity pointer `0`.
  - `always`: opacity tetap `1` setelah 2700 ms.
  - `reduced-motion`: jalankan sekali dengan `matchMedia` di-stub mengembalikan `true`; `transition` pointer `none`.
  Nama kasus: `action_<aksi>_<mode>`, mis. `action_click_on_action`.
- [ ] **Step 3: Run** `cargo test -p app --test action_js` dan `cargo run -p app -- --self-test` → gagal.
- [ ] **Step 4: Implementasi** sesuai Interfaces; setiap file JS di bawah 200 baris.
- [ ] **Step 5: Verifikasi** — kedua tes PASS; `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(bridge): port mochi action template and cyan pointer overlay`

---

### Task 3: Interaksi halaman (P03-T3)

**Files:**
- Create: `app/src/agent_host/actions/mod.rs` (router), `actions/page.rs` (aksi JS), `actions/wait.rs` (rumus waktu tunggu), `actions/completion.rs` (kirim observasi dari task async), `app/src/bridge/eval_async.rs`, `crates/agentic-core/src/tools/key_alias.rs`, `crates/agentic-core/src/tools/risk.rs`, `crates/agentic-core/src/agent/observation_event.rs`
- Modify: `app/src/agent_host/executor.rs` (menjadi tipis, mendelegasikan ke `actions`), `app/src/agent_host/models.rs` (simpan `Sender<CompletionEvent>` di eksekutor), `crates/agentic-core/src/agent/completion.rs`, `agent/tick.rs`, `agent/observation.rs`, `agent/state.rs` (`state_changed`, `verified`), `crates/agentic-core/src/tools/action_mapping.rs`
- Test: `crates/agentic-core/tests/agent_completion.rs`, `crates/agentic-core/tests/key_alias.rs`, `app/tests/action_wait.rs`, self-test `app/src/selftest/interaction_cases.rs`

**Interfaces:**
- Produces (core):
  - `pub struct Observation { pub text: String, pub attachments: Vec<Value>, pub not_before: Instant }`
  - `CompletionEvent::Observation(Observation)` menggantikan varian lama. `tick` memanggil `push_observation` (pesan `tool`) lalu menambahkan `attachments` sebagai pesan `user`, menyetel `pending_at = max(now, not_before)`. Completion yang datang saat `running == false` dan `awaiting_completion == false` dibuang.
  - `pub fn key_alias_action(name: &str) -> Option<Value>` — nama tombol langsung (`enter`, `return`, `tab`, `escape`, `esc`, `backspace`, `delete`, `space`, `arrowup`/`arrowdown`/`arrowleft`/`arrowright` dan bentuk `up`/`down`/`left`/`right`, `pageup`, `pagedown`, `home`, `end`, satu huruf/angka, kombinasi `ctrl+a`/`cmd+k`) menjadi `{"action":"press","key":"<KeyName DOM>"}` atau `{"action":"shortcut","keys":...}` untuk kombinasi. `tool_call_to_action` memanggilnya untuk nama yang tidak ada di skema.
  - `pub enum Risk { Read, Write, External }` dan `pub fn page_action_risk(name: &str, action: &Value) -> Risk` (scroll/hover Read; batch/eval_js External; selain itu Write; `is_destructive` dipindah P04-T1, di sini selalu `false`).
- Produces (app):
  - `pub async fn eval_async(webview: &Webview, body: &str, limit: Duration) -> Result<Value, String>` lewat `call_async_javascript_function` (body `return await (<js>);`).
  - `pub fn action_wait(name: &str, action: &Value) -> Duration` dengan nilai di Global Constraints.
  - `pub fn is_failed_snippet(snippet: &str) -> bool`.
  - Alur aksi JS: log `→ {name} {describe}`; set `state_changed` kecuali scroll/hover; `consent` (no-op); spawn eval `action_js(action, settings.agent_pointer_mode)`; hasil dipotong 1200 karakter; bila `eval_js`, `batch`, atau gagal, log `  ↳ {snippet}`; kirim `Observation { text: "Hasil aksi {name}: {snippet}", not_before: dispatched_at + action_wait }`. Error JS → snippet `js error`. Tidak ada tab aktif → `ActionOutcome::Stop { reason: NO_ACTIVE_TAB }`.

- [ ] **Step 1: Tulis tes core yang gagal**

```rust
#[test]
fn completion_waits_until_not_before() { /* Async → kirim Observation dengan not_before = now+1100ms; tick(now) mendorong pesan tool, pending_at == not_before, advance belum dipanggil */ }

#[test]
fn image_attachment_follows_tool_message() { /* pesan terakhir: tool lalu user berisi image_url */ }

#[test]
fn completion_after_stop_is_ignored() { /* stop() lalu kirim completion: messages tidak bertambah */ }

#[test]
fn direct_key_names_become_press() {
    assert_eq!(tool_call_to_action("enter", &json!({}))["key"], "Enter");
    assert_eq!(tool_call_to_action("arrowdown", &json!({}))["key"], "ArrowDown");
    assert_eq!(tool_call_to_action("escape", &json!({}))["action"], "press");
    assert_eq!(tool_call_to_action("ctrl+a", &json!({}))["keys"], "ctrl+a");
    assert_eq!(tool_call_to_action("unknown_tool", &json!({}))["action"], "unknown_tool");
}
```

`app/tests/action_wait.rs`: batch 3 langkah delay 350 → 1750 ms; batch 20 langkah delay 5000 → 15000; eval_js 600; drag 1200; click 1100; `is_failed_snippet` untuk `js error`, `error: x`, `element not found`, `clicked overlay <div> above e3`.

- [ ] **Step 2: Tulis self-test yang gagal** (`interaction_cases.rs`), menjalankan eksekutor sungguhan (bukan hanya JS) terhadap `actions.html` dan menunggu completion lewat kanal:
  - C03 `click` ref → counter naik, observasi `Hasil aksi click: clicked e<N>`.
  - C04 `type` ke input dan `contenteditable` → nilai berubah.
  - C05 `hover` → kelas hover menyala.
  - C06 `drag` dari kotak A ke B → koordinat tercatat.
  - C07 `scroll` dy 700 → `scrollY` 700.
  - C08 `select` dan `check` → nilai dan `checked` berubah.
  - C09 `press` `Enter` dan `shortcut` `ctrl+a` → `keydown` tercatat; nama langsung `escape` sampai ke `press`.
  - `click_xy` ke canvas → koordinat klik tercatat.
  - `batch` 3 langkah → `batch_returns_joined_results` (`1:… | 2:… | 3:…`).
  - `wait_selector` untuk elemen yang muncul setelah 500 ms → `wait_selector_reports_found`.
  - `eval_js` `return 1+1` → `Hasil aksi eval_js: 2`.
  - `navigation_during_click_completes`: klik link yang berpindah halaman → completion tetap datang.
- [ ] **Step 3: Run** → gagal.
- [ ] **Step 4: Implementasi.** `wait_selector` memakai jalur JS yang sama (log `⏳ menunggu selector/teks: …`), `inspect_page` dan `browser_diagnostics` memakai `eval` biasa dengan teks Mochi (`🔎 browser_inspect_page`, `🩺 browser_get_diagnostics`, fallback `{"error":"inspect failed"}` dan `{"error":"diagnostics unavailable"}`). Aksi yang tidak dikenal: log dan observasi `Unknown action: {name}`, tunggu 600 ms.
- [ ] **Step 5: Verifikasi** — semua tes PASS; jalankan app, minta Qwen "klik tombol Sign in di halaman fixture" dan lihat pointer cyan bergerak (cek manual); `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(agent): run page interaction tools through the action template`

---

### Task 4: Upload dan dialog (P03-T4)

**Files:**
- Create: `crates/agentic-core/src/agent/page_guards.rs`, `app/src/bridge/dialog.rs`, `app/src/bridge/upload.rs`, `app/src/agent_host/actions/page_guard_actions.rs`, `app/ui/selftest/dialogs.html`
- Modify: `app/src/tabs/views.rs` (sambung sinyal WebKit saat webview tab dibuat), `app/src/agent_host/ticker.rs` (kuras event dialog setiap tick), `app/Cargo.toml` (`gtk`)
- Test: `crates/agentic-core/tests/page_guards.rs`, self-test `app/src/selftest/dialog_cases.rs`

**Interfaces:**
- Produces (core):
  - `pub struct PageGuards { confirm: Option<(Instant, bool)>, upload: Option<(Instant, PathBuf, String)>, events: Vec<String> }`
  - `fn queue_confirm(&mut self, accept: bool, now: Instant)`, `fn take_confirm(&mut self, now: Instant) -> bool` (kedaluwarsa 45 dtk → `false`), `fn queue_upload(&mut self, path: PathBuf, document_url: String, now: Instant)`, `fn take_upload(&mut self, document_url: &str, now: Instant) -> Option<PathBuf>` (URL dokumen harus sama, file harus ada), `fn record(&mut self, event: String)` (maks 32), `fn drain(&mut self) -> Vec<String>`.
  - `pub fn upload_page_allowed(url: &str) -> bool` — hanya `https`.
- Produces (app):
  - `bridge::dialog::attach(webview: &Webview, app: AppHandle)` — `connect_script_dialog`: bila webview adalah tab aktif dan run berjalan, alert ditutup dengan event `Alert dialog auto-closed: {text}`; confirm dijawab dari `take_confirm` dengan event `Confirm dialog '{text}' answered OK|Cancel`; prompt diperlakukan seperti confirm (OK memakai teks default) dengan event `Prompt dialog '{text}' answered OK|Cancel`. Selain itu kembalikan `false` agar WebKitGTK menampilkan dialog default.
  - `bridge::upload::attach(...)` — `connect_run_file_chooser`: bila tab agent, pilih file dari `take_upload` dengan event `One approved file was selected.`, atau batalkan dengan event `File picker cancelled. Stage a single user-approved file before opening the picker.`
  - `upload_file`: path di-`canonicalize`, harus file, halaman https; lalu `gtk::MessageDialog` modal `Allow Mochi to select this file?` dengan teks `{path}\n\nWebsite: {origin}` dan tombol `Cancel` / `Allow One Upload`. Observasi verbatim Mochi: `File approved for the next picker on this page within 45 seconds.`, `File selection was cancelled or the page changed.`, `Select an existing local file for a secure HTTPS page.`
  - `handle_dialog`: `Next confirm on this page will be accepted.` / `...cancelled.` / `There is no active agent page.`
  - Tick: setiap event di-log `🪟 {ev}` dan, bila run berjalan, ditambahkan sebagai pesan `user`.

- [ ] **Step 1: Tulis tes core yang gagal** — `confirm_expires_after_45_seconds`, `upload_requires_same_document_and_existing_file`, `events_are_capped_at_32`, `only_https_pages_accept_uploads`.
- [ ] **Step 2: Tulis self-test yang gagal** — fixture `dialogs.html` memanggil `confirm`, `alert`, `prompt` saat tombol diklik dan menulis hasilnya ke DOM: `handle_dialog accept=true` lalu klik → DOM `true` dan event tercatat; tanpa antrean → `false`; `alert` tidak menggantung eval; `upload_file` di halaman `tauri://` → observasi `Select an existing local file for a secure HTTPS page.`
- [ ] **Step 3: Run** → gagal.
- [ ] **Step 4: Implementasi.**
- [ ] **Step 5: Verifikasi manual upload (butuh user).** Jalankan app, buka halaman https dengan `<input type=file>` (mis. `https://www.w3schools.com/tags/tryit.asp?filename=tryhtml5_input_type_file` atau halaman yang user pilih), minta agent `upload_file` sebuah file lalu klik input; dialog GTK muncul, setelah `Allow One Upload` nama file tampil di input. Lalu tes PASS dan `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(bridge): answer page dialogs and stage approved uploads for the agent`

---

### Task 5: Navigasi dan tab (P03-T5)

**Files:**
- Create: `crates/agentic-core/src/context/mod.rs`, `context/mentions.rs`, `context/merge.rs`, `app/src/agent_host/actions/navigation.rs`, `app/src/agent_host/actions/tabs.rs`, `app/src/agent_host/mentions.rs`, `app/assets/js/snapshot_text.js`
- Modify: `crates/agentic-core/src/lib.rs`, `crates/agentic-core/src/agent/state.rs` (`collecting`), `agent/advance.rs` (tunggu bila `collecting > 0`), `app/src/agent_host/ops.rs` (kumpulkan mention saat `agentChat` memulai run), `app/src/agent_host/executor.rs`
- Test: `crates/agentic-core/tests/context_mentions.rs`, `app/tests/executor.rs` (gerbang URL), self-test `app/src/selftest/navigation_cases.rs`

**Interfaces:**
- Produces (core):
  - `pub enum Mention { Active, All, Tab(usize), Group(String) }`, `pub fn parse_mentions(prompt: &str) -> (String, Mention)` verbatim Mochi.
  - `pub struct TabCtx { pub index: usize, pub title: String, pub url: String, pub text: String }`, `pub fn merge(tabs: &[TabCtx], budget_chars: usize) -> (String, Vec<Value>)` verbatim Mochi.
  - `pub fn referenced_tabs(mention: &Mention, tab_count: usize) -> Vec<usize>` (1-based mention → indeks 0-based, maks 8).
  - `pub const SNAPSHOT_TEXT_CHARS: usize = 1600;`, `pub const MAX_MENTION_TABS: usize = 8;`
- Produces (app):
  - `navigate` (perilaku Plan 02 ditambah `state_changed` dan `consent` Write bila host berubah), `back` (`→ back`, `go_back` WebKitGTK, 2000 ms), `open_tab` (`↗ open_tab {url}`, tab baru menjadi target agent, 1800 ms), `switch_tab` (`⇄ switch_tab {n}`, 800 ms, indeks 1-based, invalid → `switch_tab index {n} tidak valid`), `close_tab` (`✕ close_tab {n}`, 500 ms, invalid → `close_tab index {n} tidak valid`), `list_tabs` (`📑 {n} tab terbuka`, observasi `Open tabs:\n[t1] {title} <{url}>`), `wait_for` (`→ wait {ms} ms`).
  - Mention: saat run baru, untuk setiap tab rujukan jalankan `SNAPSHOT_JS` (port `context.rs` baris 13, 1600 karakter) lewat `eval` ke webview tab itu, tambahkan pesan `user` `Konteks live [t{n}] {title} <{url}>:\n{text}`, turunkan `collecting`; `advance` tidak berjalan selama `collecting > 0`. Daftar `Referenced tabs (@mention):` ditambahkan ke system prompt. Mention dihapus dari teks tugas.

- [ ] **Step 1: Tulis tes yang gagal** — port tes Mochi `mentions_are_parsed_and_removed` dan `merge_stays_within_budget_and_keeps_citations` (700 karakter); `missing_tab_mention_collects_nothing` (`@tab 9` dengan 2 tab → kosong); `advance_waits_while_collecting`; tes gerbang URL: `javascript:alert(1)`, `file:///etc/passwd`, `data:text/html,x`, `example.com` ditolak untuk `navigate` dan `open_tab`.
- [ ] **Step 2: Tulis self-test yang gagal** — C01: `navigate` ke fixture lain → URL tab aktif berubah; `back` kembali; `open_tab` 2 tab, `list_tabs` mencantumkan 3, `switch_tab 1` mengaktifkan tab pertama, `close_tab 3` menutup; `switch_tab 9` → observasi tidak valid. C11: chat `bandingkan @tab 1 @tab 2` (mention terakhir menang, sama dengan Mochi) → pesan `Konteks live [t2]` ada dan tab lain tidak dimutasi (URL dan judul tetap).
- [ ] **Step 3: Run** → gagal.
- [ ] **Step 4: Implementasi.**
- [ ] **Step 5: Verifikasi** — tes PASS; live ke Qwen: "buka example.com di tab baru lalu kembali ke tab pertama" berhasil (cek manual); `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(agent): add navigation, tab tools, and @tab mentions`

---

### Task 6: Visual (P03-T6)

**Files:**
- Create: `app/src/bridge/snapshot_image.rs`, `app/src/agent_host/actions/visual.rs`, `crates/agentic-core/src/agent/observation_store.rs`, `crates/agentic-core/src/agent/evidence.rs`
- Modify: `app/Cargo.toml` (`base64`, `gdk-pixbuf`, `cairo-rs` versi yang ditarik `webkit2gtk`), `crates/agentic-core/src/agent/state.rs` (`obs_store`), `crates/agentic-core/src/settings/paths.rs` (`evidence_dir()` = `data_dir/agent-evidence`)
- Test: `crates/agentic-core/tests/agent_visual.rs`, `crates/agentic-core/tests/llm_routing.rs` (tambah kasus), self-test `app/src/selftest/visual_cases.rs`

**Interfaces:**
- Produces (core):
  - `pub struct ObservationStore` dengan `insert(String) -> String` (`obs#N`), `get(&str) -> Option<&str>`, `clear()`; diisi oleh `compact_page_observations` di P04-T5.
  - `pub fn screenshot_observation(path: &str, png_base64: Option<String>) -> Observation` — dengan vision: teks `Screenshot PNG tersimpan di {path}. Validasi hasil secara visual: …` plus attachment `image_url` `data:image/png;base64,…`; tanpa vision: `Screenshot saved to {path} (no vision model configured; inspect via DOM/OCR or configure a vision model to validate visually).`
  - `pub fn visual_observation(path: &str, jpeg_base64: &str, question: &str) -> Observation` — dua teks Mochi (dengan dan tanpa pertanyaan).
  - `pub const NO_VISION_MESSAGE: &str` — teks `inspect_visual is unavailable because no vision-capable model is configured. …` verbatim.
  - `pub fn recall_observation(store: &ObservationStore, id: &str) -> String` — `[{id}] {body}` dipotong 6000, atau `Observasi '{id}' tidak ditemukan.`
- Produces (app):
  - `pub async fn snapshot_png(webview: &Webview) -> Result<Vec<u8>, String>` dan `snapshot_jpeg(...)` lewat `WebViewExt::snapshot(SnapshotRegion::Visible, SnapshotOptions::NONE)` → `cairo::ImageSurface` → `gdk_pixbuf` (`pixbuf_get_from_surface`, `save_to_bufferv("png"|"jpeg")`).
  - `screenshot`: simpan `step-{stamp}.png`, log `📸 Bukti + vision: {path}` atau `📸 Bukti: {path}`, set `verified`; gagal → `⚠ Screenshot failed.` dan observasi `Screenshot failed; continue with DOM/canvas coordinates.`
  - `inspect_visual`: tanpa vision → `⚠ No vision model configured.` dan `NO_VISION_MESSAGE`; dengan vision simpan `visual-{stamp}.jpg`, log `👁 Snapshot visual dikirim ke model: {path}`, set `verified`.
  - `recall_observation`: log `🔍 recall {id}`.
- Routing: `route_models` dari Plan 01 sudah memprioritaskan model vision saat pesan berisi gambar; tiket ini menambah tes yang membuktikannya untuk attachment dari `screenshot`.

- [ ] **Step 1: Tulis tes core yang gagal** — `screenshot_without_vision_is_text_only`, `screenshot_with_vision_attaches_png`, `inspect_visual_question_variant`, `recall_unknown_observation`, `recall_truncates_to_6000`, `image_attachment_routes_to_vision_model`.
- [ ] **Step 2: Tulis self-test yang gagal** — `screenshot` di fixture menghasilkan file PNG valid (magic `\x89PNG`) di `agent-evidence` scratch; `snapshot_jpeg` menghasilkan magic `\xFF\xD8`; C17 jalur tanpa OCR: dengan model palsu ber-vision, `inspect_visual` menambah attachment JPEG, lalu `click_xy` ke koordinat tengah canvas mencatat klik di canvas.
- [ ] **Step 3: Run** → gagal.
- [ ] **Step 4: Implementasi.**
- [ ] **Step 5: Verifikasi** — tes PASS; live dengan Qwen (text-only): `inspect_visual` mengembalikan pesan tanpa vision dan run lanjut; `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(agent): add screenshot, inspect_visual, and observation recall`

---

### Task 7: Rencana dan kontrol run (P03-T7)

**Files:**
- Create: `crates/agentic-core/src/agent/milestones.rs`, `agent/question.rs`, `agent/builtin.rs`, `agent/builtin_plan.rs`, `agent/builtin_run.rs`, `app/src/agent_host/actions/assert.rs`, `app/ui/selftest/form.html`
- Modify: `crates/agentic-core/src/agent/dispatch.rs` (coba `builtin` sebelum eksekutor), `agent/completion.rs` (`AskUser { question: Question }`), `agent/control.rs` (`hydrate_payload` mengisi `milestones` dan `question`), `agent/state.rs` (`milestones`, `scratchpad`, `verify_nagged`, `last_summary`, `need_continuation`), `agent/reply_handler.rs`, `app/ui/js/question.js` (pilihan bila ada)
- Test: `crates/agentic-core/tests/agent_builtin.rs`, self-test `app/src/selftest/form_cases.rs`

**Interfaces:**
- Produces (core):
  - `pub enum MilestoneStatus { Pending, InProgress, Done, Failed }` dengan `from_str_loose` dan `as_str` verbatim; `pub struct Milestone { pub title: String, pub status: MilestoneStatus, pub note: String }` (`Serialize`).
  - `pub struct Question { pub text: String, pub choices: Vec<String> }` dengan `from_action` verbatim (maks 5 pilihan, 200 karakter, dedupe setelah trim).
  - `fn try_builtin(&mut self, action: &Value, now: Instant) -> Option<ActionOutcome>` untuk:
    - `plan`: `milestones` atau `steps`; pertama `InProgress`; log `🗺 Plan ({n} milestones): a → b`; observasi `Plan ({n} milestones) saved. Success criteria: {success}. Start milestone 0 and update it via milestone_update when done.`
    - `milestone_update`: `index` atau `title` (contains, case-insensitive); `Done` memajukan pending berikutnya ke `InProgress`; log `📌 Milestone {i+1} [{status}]: {title}`.
    - `todo`: `add` (`Todo ditambah: {text}`), `done` (`Todo #{idx} selesai: {title}` / `Todo #{idx} tidak ditemukan.`), `list` (`[{i}] {Status:?} {title}` atau `Todo masih kosong.`).
    - `note` (alias): 280 karakter, scratchpad maks 16 tanpa duplikat, log `📝 Note: {clean}`, observasi `Saved to working memory ({n} facts). Continue next action.`
    - `ask_user`: `Question::from_action`; log `❓ {text}`; observasi `Waiting for the user's reply to {json}`; sisa `tool_queue` dijawab `Skipped while awaiting the user's answer. Reconsider after the reply.`; status `Waiting for your reply`; pertanyaan kosong → `Supply a nonempty question to ask_user.`
    - `done`: in-progress → done, log `✅ {summary}`, status `Done`. Verify gate ditambahkan di P04-T4, `remember` di P05-T1, harness di P09-T1.
    - `need_continuation` (juga `status: NEED_CONTINUATION` di JSON teks): payload disimpan untuk P04-T7; karena handoff belum ada, jalur Mochi saat Auto-Continuation mati: log `⏸ Auto-Continuation is disabled in Settings — click Resume to continue.`, pause, status `Paused (auto-continue off)`.
    - `wait_for`: dipindah dari app ke builtin karena murni waktu.
  - `assert` (app, butuh halaman): `assert_js` verbatim; log `✔ assert “{text}”` atau `✕ assert “{text}”`; observasi `assert(“{text}”) = {ok}`; `true` menyetel `verified`.
  - Jawaban user: `chat` saat `question` ada mengirim `User answer: {text}` (perilaku Plan 02 tetap), pilihan dari kartu UI dikirim sebagai teks pilihan.

- [ ] **Step 1: Tulis tes core yang gagal** — port tes `mochi_question.rs` (4 kasus); `plan_marks_first_in_progress`; `milestone_done_advances_next`; `milestone_by_title`; `todo_add_done_list`; `note_dedupes_and_caps_16`; `ask_user_skips_queued_calls_and_pauses`; `ask_user_then_answer_resumes`; `need_continuation_pauses_with_auto_continue_message`; `hydrate_lists_milestones`.
- [ ] **Step 2: Tulis self-test yang gagal** — C10: fixture `form.html` dengan 3 field dan tombol submit yang menampilkan `Terima kasih, data tersimpan`; jalankan urutan `plan` → `type` ×3 → `click` submit → `wait_selector` teks konfirmasi → `assert` teks itu → `done`. Bukti: `assert(“Terima kasih, data tersimpan”) = true`, milestone selesai, status `Done`.
- [ ] **Step 3: Run** → gagal.
- [ ] **Step 4: Implementasi.**
- [ ] **Step 5: Verifikasi** — tes PASS; live ke Qwen: "isi form di halaman fixture lalu verifikasi" berhasil sampai `done`, dan "tanyakan saya warna favorit sebelum lanjut" memunculkan kartu pertanyaan lalu lanjut setelah dijawab (cek manual); `bash scripts/check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(agent): add plan, milestones, todo, ask_user, assert, and run control`

---

## Self-review

- Cakupan roadmap: T1 skema 91 dan `every_tool_maps_to_a_legacy_action` → Task 1. T2 `ACTION_TPL`, mode `off`/`on_action`/`always`, reduced-motion → Task 2. T3 13 aksi interaksi dan nama tombol langsung → Task 3. T4 `upload_file`, `handle_dialog` alert/confirm/prompt → Task 4. T5 gerbang URL, `back`, tab, `wait_for`, `wait_selector`, `@tab N`/`@all` → Task 5 (dengan `wait_selector` dari Task 3 dan `wait_for` dari Task 7). T6 `inspect_visual`, `screenshot`, `recall_observation`, routing vision, C17 tanpa OCR → Task 6. T7 `plan`, `milestone_update`, `todo`, `assert`, `need_continuation`, `ask_user`, `done`, alias `note`, `inspect_page`, `browser_diagnostics` → Task 7 dan Task 3.
- Ditunda dengan sengaja ke plan lain dan tercatat di roadmap: approval (P04-T1/T2), retry dan stagnasi (P04-T3), verify gate (P04-T4), kompaksi `obs#N` (P04-T5), handoff (P04-T7), `screen_text` dan OCR (P08-T4).
