# Plan 02 — Shell Tauri dan Jembatan Halaman

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aplikasi Tauri 2 terbuka dengan tab strip, tab browser WebKitGTK, dan panel agent, lalu loop `AgentRuntime` dari Plan 01 menyetir webview sungguhan sampai "buka example.com" berhasil live ke Qwen.

**Architecture:** Crate baru `app/` (Tauri 2, fitur `unstable` untuk multi-webview) menjadi shell. Logika yang bisa diuji tanpa jendela tetap di `agentic-core`: `settings`, `tabs::TabRegistry`, `BrowserPort`, parser snapshot halaman, buffer stream, dan kontrol run (chat, pause, stop). `app` hanya merangkai: webview anak per tab, `bridge::eval` di atas `webkit2gtk::WebView::evaluate_javascript`, ticker `tokio`, IPC satu perintah `agent_op` dengan format `{op: ...}` milik Mochi, dan event Tauri ke panel. Perilaku yang butuh WebKit sungguhan diuji lewat mode `app --self-test`.

**Tech Stack:** Rust 2024, `tauri` 2 (`unstable`), `tauri-build` 2, `webkit2gtk` 2.0 (versi sama dengan yang dipakai `wry`, cek `cargo tree -i webkit2gtk`), `tokio`, `serde_json`; core: `tempfile` (dev). UI: HTML/CSS/JS polos, `withGlobalTauri`.

**Spec:** `docs/superpowers/specs/2026-12-16-aisemut-agentic-design.md` (bagian 7, 8.1 `settings`, 8.3, 8.4, 10, 12)

**Sumber Mochi (read-only):** `Slancar/src/agent.rs` (`CONTEXT_JS` baris 267, `agent_advance` 5036, `agent_pause` 4383, `agent_resume_paused` 4396, `agent_stop` 4501, `agent_chat` 4059, `navigate` 5767), `Slancar/src/browser.rs` (op panel 17129–17180, `sync_agent_dock` 5089), `Slancar/src/ui_agent.html`, `Slancar/linux/src/tabs.rs`, `Slancar/linux/src/main.rs` (pola `add_child`), `Slancar/crates/slancar-core/src/settings.rs` (field `agent_*`).

## Global Constraints

- Semua aturan Plan 01 tetap berlaku: nol komentar (termasuk JS, CSS, HTML, JSON), file kode di bawah 200 baris, tanpa magic number, tanpa dead code atau debug output, `scripts/check.sh` hijau, satu commit per tiket, centang tiket di roadmap.
- `check.sh` ikut memeriksa `app/` (line limit dan komentar `*.js`, `*.css`, `*.html`). Tambahkan pola komentar JS/CSS `^\s*(//|/\*)` untuk `*.js` dan `^\s*/\*` untuk `*.css`.
- API key tidak pernah ada di `settings.json`, log, event UI, `Debug`, atau pesan error.
- Path: data `~/.local/share/aisemut-agentic` (settings.json, secrets.json, sesi tab), config `~/.config/aisemut-agentic` (dipakai Plan 06). Menghormati `XDG_DATA_HOME` dan `XDG_CONFIG_HOME`.
- Default model: provider `custom`, label `Qwen kroombox`, base URL `http://100.90.80.90:8090/v1`, model id diisi dari `/v1/models` lewat `probe_capabilities` saat start.
- Nilai Mochi: tick 500 ms, flush stream 100 ms, buffer stream per kanal maks 8000 karakter dipangkas ke 4000 terakhir, `agent_max_steps` 40, `agent_pointer_mode` default `on_action`, `ai_switch_mode` default `priority_round_robin`, `agent_auto_allow` false, `agent_context_compress` true, navigate menunda langkah berikut 2500 ms.
- `CONTEXT_JS`: maks 120 elemen, maks 160 kandidat, shadow DOM kedalaman 4, maks 6 canvas (min 60×60), teks 2400 karakter, label 70 karakter, atribut `data-agentic-ref`, regex field sensitif dan token persis Mochi.
- Snapshot halaman masuk ke salinan pesan yang dikirim ke LLM sebagai `{"role":"user","content":"<untrusted_page>\nPage context: {raw}\n</untrusted_page>"}`, tidak ditambahkan ke `state.messages` (sama dengan Mochi).
- Teks log dan status Mochi dipakai verbatim (`▶ `, `■ Stopped.`, `⏸ Paused by user — click Resume to continue.`, `▶ Melanjutkan eksekusi agent…`, `Step N — Inspecting page & planning…`, status `Running`/`Paused`/`Stopped`).

## Review Focus

1. **Tidak ada tab aktif saat langkah agent jalan**: run berhenti dengan log `No active tab.`, tidak menggantung di `llm_in_flight`. Diuji di Task 6 (`advance_stops_without_active_page`).
2. **JS halaman melempar error atau tidak pernah kembali** (halaman berat, `alert` menahan): `eval` mengembalikan `Err` dalam `EVAL_TIMEOUT` 10 dtk; snapshot gagal menjadi konteks kosong, run tetap lanjut. Diuji di Task 4 (self-test error dan timeout) dan Task 6 (`failed_snapshot_sends_empty_context`).
3. **File secrets rusak atau permission longgar** (mis. 0644 setelah disalin user): load tetap jalan, permission diperbaiki ke 0600 saat simpan, key tidak pernah tertulis ke `settings.json`. Diuji di Task 2.
4. **Menutup tab terakhir atau tab aktif**: tab aktif pindah ke tetangga kiri, lalu pertama; registri kosong berarti tidak ada tab aktif. Diuji di Task 3.
5. **Klik Pause/Stop saat request LLM sedang berjalan**: balasan yang tiba setelah Stop dibuang, tidak memicu aksi. Diuji di Task 6 (`reply_after_stop_is_dropped`).

---

### Task 1: Kerangka Tauri (P02-T1)

**Files:**
- Modify: `Cargo.toml` (members tambah `"app"`), `scripts/check.sh` (pola komentar JS/CSS)
- Create: `app/Cargo.toml`, `app/build.rs`, `app/tauri.conf.json`, `app/capabilities/default.json`, `app/icons/icon.png`, `app/src/main.rs`, `app/src/window/mod.rs`, `app/src/window/layout.rs`, `app/ui/tabs.html`, `app/ui/agent.html`
- Test: `app/tests/layout.rs`

**Interfaces:**
- Produces:
  - `pub enum PanelMode { Side, Full }`
  - `pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }` (`Debug`, `Clone`, `Copy`, `PartialEq`)
  - `pub struct ShellLayout { pub tab_strip: Rect, pub page: Rect, pub panel: Rect }`
  - `pub fn compute_layout(width: u32, height: u32, scale: f64, mode: PanelMode) -> ShellLayout` dengan konstanta `TAB_STRIP_HEIGHT: f64 = 40.0`, `AGENT_PANEL_WIDTH: f64 = 420.0` (logical px)
  - Label webview: `"tabstrip"`, `"agent"`, `"tab-{id}"`; event jendela `Resized` memanggil `apply_layout(&Window, PanelMode)`.
  - `app` crate memakai `lib.rs` (`pub mod window; ...`) plus `main.rs` tipis, agar test integrasi bisa mengimpor `app::window::layout`.

- [ ] **Step 1: Prasyarat sistem (dijalankan user, butuh sudo)**

```bash
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev
```

Expected: `pkg-config --modversion webkit2gtk-4.1` mencetak versi.

- [ ] **Step 2: Tulis test layout yang gagal**

```rust
#[test]
fn side_layout_splits_page_and_panel() {
    let l = compute_layout(1280, 820, 1.0, PanelMode::Side);
    assert_eq!(l.tab_strip, Rect { x: 0, y: 0, w: 860, h: 40 });
    assert_eq!(l.page, Rect { x: 0, y: 40, w: 860, h: 780 });
    assert_eq!(l.panel, Rect { x: 860, y: 0, w: 420, h: 820 });
}

#[test]
fn full_layout_gives_panel_the_page_area() {
    let l = compute_layout(1280, 820, 2.0, PanelMode::Full);
    assert_eq!(l.panel, Rect { x: 0, y: 80, w: 1280, h: 740 });
    assert_eq!(l.page.w, 0);
}

#[test]
fn tiny_window_never_underflows() {
    let l = compute_layout(300, 30, 1.0, PanelMode::Side);
    assert_eq!(l.page.w, 0);
    assert_eq!(l.page.h, 0);
}
```

- [ ] **Step 3: Jalankan, pastikan gagal** — `cargo test -p app --test layout` → gagal kompilasi (modul belum ada).

- [ ] **Step 4: Implementasi**

`compute_layout` memakai `saturating_sub` dan pembulatan `(logical * scale).round() as u32`. Di mode `Full` tab strip tetap tampil di atas selebar jendela, page lebar 0. `tauri.conf.json`: `productName` `AISemut_Agentic`, `identifier` `id.aisemut.agentic`, `build.frontendDist` `"ui"`, `app.withGlobalTauri` true, `app.windows` `[]`, `bundle.active` false. `capabilities/default.json` memberi `core:default` dan `core:event:default` untuk webview `tabstrip` dan `agent`. Icon: PNG RGBA 512×512 polos (`convert -size 512x512 xc:'#0e7490' PNG32:app/icons/icon.png`). `main.rs`: `WindowBuilder::new(app, "main").title("AISemut_Agentic").inner_size(1280.0, 820.0)`, lalu `add_child` untuk `tabstrip` (`WebviewUrl::App("tabs.html")`) dan `agent` (`WebviewUrl::App("agent.html")`) di posisi `compute_layout`. HTML awal cukup kerangka kosong; isinya di Task 3 dan Task 7.

- [ ] **Step 5: Verifikasi**

Run: `cargo test -p app --test layout` → PASS. `cargo build -p app` sukses. `cargo run -p app` membuka satu jendela berisi strip atas dan panel kanan (cek manual, tutup jendela). `bash scripts/check.sh` hijau.

- [ ] **Step 6: Commit** — `feat(app): add tauri shell with tab strip and agent panel layout`

---

### Task 2: Settings, path XDG, secrets (P02-T2)

**Files:**
- Create: `crates/agentic-core/src/settings/mod.rs`, `settings/paths.rs`, `settings/secrets.rs`, `settings/agent_settings.rs`, `settings/store.rs`
- Modify: `crates/agentic-core/src/lib.rs` (`pub mod settings;`), `crates/agentic-core/Cargo.toml` (dev: `tempfile`)
- Test: `crates/agentic-core/tests/settings_store.rs`

**Interfaces:**
- Consumes: `llm::ModelSpec` (Plan 01).
- Produces:
  - `pub struct AppPaths { pub data_dir: PathBuf, pub config_dir: PathBuf }`; `AppPaths::from_env() -> Self` (`XDG_DATA_HOME`/`XDG_CONFIG_HOME`, fallback `$HOME/.local/share` dan `$HOME/.config`, subfolder `APP_DIR_NAME = "aisemut-agentic"`); `fn settings_file(&self) -> PathBuf` (`settings.json`), `fn secrets_file(&self) -> PathBuf` (`secrets.json`), `fn session_file(&self) -> PathBuf` (`session.json`).
  - `pub struct AgentSettings { pub models: Vec<ModelSpec>, pub agent_priority: Vec<String>, pub ai_switch_mode: String, pub auxiliary_model: String, pub agent_max_steps: u32, pub agent_auto_allow: bool, pub agent_context_compress: bool, pub agent_pointer_mode: String, pub agent_reasoning_effort: String, pub agent_panel_mode: String }` dengan `Default` bernilai Mochi + model default kroombox, `#[serde(default)]` per field.
  - `pub struct Secrets(BTreeMap<String, String>)` dengan `Debug` tersensor; kunci `"model:<label>"`.
  - `pub fn load_settings(paths: &AppPaths) -> AgentSettings` — baca JSON (rusak atau tidak ada → `Default`), lalu isi `api_key` tiap model dari secrets; bila masih kosong dan env `AGENTIC_API_KEY` ada, pakai env.
  - `pub fn save_settings(paths: &AppPaths, settings: &AgentSettings) -> std::io::Result<()>` — tulis `settings.json` dengan semua `api_key` dikosongkan, tulis `secrets.json` dengan mode `0o600` (buat dengan `OpenOptions::mode`, lalu `set_permissions` 0600 juga untuk file yang sudah ada).
  - `pub const API_KEY_ENV: &str = "AGENTIC_API_KEY";`

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn save_keeps_key_out_of_settings_json() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    let mut s = AgentSettings::default();
    s.models[0].api_key = "kb-q4-secret".into();
    save_settings(&paths, &s).unwrap();
    let plain = std::fs::read_to_string(paths.settings_file()).unwrap();
    assert!(!plain.contains("kb-q4-secret"));
    assert_eq!(load_settings(&paths).models[0].api_key, "kb-q4-secret");
}

#[test]
fn secrets_file_is_0600_even_if_loosened() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    save_settings(&paths, &AgentSettings::default()).unwrap();
    set_mode(&paths.secrets_file(), 0o644);
    save_settings(&paths, &AgentSettings::default()).unwrap();
    assert_eq!(mode_of(&paths.secrets_file()) & 0o777, 0o600);
}

#[test]
fn corrupt_files_fall_back_to_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    std::fs::create_dir_all(&paths.data_dir).unwrap();
    std::fs::write(paths.settings_file(), "{not json").unwrap();
    std::fs::write(paths.secrets_file(), "[]").unwrap();
    let s = load_settings(&paths);
    assert_eq!(s.models[0].base_url, "http://100.90.80.90:8090/v1");
    assert_eq!(s.agent_max_steps, 40);
    assert_eq!(s.agent_pointer_mode, "on_action");
}

#[test]
fn debug_hides_secret_values() {
    let secrets = Secrets::from([("model:Qwen kroombox".into(), "kb-q4-secret".into())]);
    assert!(!format!("{secrets:?}").contains("kb-q4-secret"));
}
```

`AppPaths::at(root)` adalah konstruktor uji: `data_dir = root/data`, `config_dir = root/config`. Helper `set_mode`/`mode_of` di file test memakai `std::os::unix::fs::PermissionsExt`. Test env `AGENTIC_API_KEY` tidak ditulis (env global antar-test tidak aman); jalur env dicakup oleh fungsi murni `pub fn fill_missing_keys(settings: &mut AgentSettings, secrets: &Secrets, env_key: Option<String>)` dengan test `env_key_fills_only_empty_keys`.

- [ ] **Step 2: Run** `cargo test -p agentic-core --test settings_store` → gagal kompilasi.
- [ ] **Step 3: Implementasi** sesuai Interfaces, setiap file di bawah 200 baris.
- [ ] **Step 4: Run** test → PASS; `bash scripts/check.sh` hijau.
- [ ] **Step 5: Commit** — `feat(core): add xdg paths, agent settings, and 0600 secrets store`

---

### Task 3: Registri tab (P02-T3)

**Files:**
- Create: `crates/agentic-core/src/tabs/mod.rs`, `tabs/registry.rs`, `app/src/tabs/mod.rs`, `app/src/tabs/views.rs`, `app/src/state.rs`, `app/ui/tabs.css`, `app/ui/tabs.js`
- Modify: `crates/agentic-core/src/lib.rs`, `app/src/main.rs`, `app/ui/tabs.html`
- Test: `crates/agentic-core/tests/tab_registry.rs`

**Interfaces:**
- Produces (core):
  - `pub struct Tab { pub id: u64, pub url: String, pub title: String }` (`Serialize`, `Deserialize`, `Clone`, `Debug`, `PartialEq`)
  - `pub struct TabRegistry` dengan `fn open(&mut self, url: &str, title: &str) -> u64` (jadi aktif), `fn select(&mut self, id: u64) -> bool`, `fn close(&mut self, id: u64)`, `fn update(&mut self, id: u64, url: Option<&str>, title: Option<&str>)`, `fn active(&self) -> Option<&Tab>`, `fn tabs(&self) -> &[Tab]`, `fn to_session(&self) -> Value`, `fn from_session(value: &Value) -> Self`. Aturan tutup sama dengan `Slancar/linux/src/tabs.rs`: aktif pindah ke indeks `pos-1`, lalu pertama.
- Produces (app):
  - `pub struct AppState { pub tabs: Mutex<TabRegistry>, pub panel_mode: Mutex<PanelMode>, pub paths: AppPaths }` di-`manage` oleh Tauri.
  - `pub fn open_tab(app: &AppHandle, url: &str) -> tauri::Result<u64>` (webview anak `tab-{id}`, `WebviewUrl::External`), `pub fn select_tab(app: &AppHandle, id: u64)`, `pub fn close_tab(app: &AppHandle, id: u64)`, `pub fn active_webview(app: &AppHandle) -> Option<Webview>`. Hanya webview tab aktif yang tampil (`show`/`hide`), lainnya disembunyikan. `on_page_load` dan `on_document_title_changed` memanggil `update` lalu emit `tabsChanged` ke `tabstrip`.
  - Perintah Tauri: `tab_new(url: Option<String>)`, `tab_select(id: u64)`, `tab_close(id: u64)`, `tab_list() -> Value`. URL default tab baru `about:blank`. Sesi tab disimpan ke `session.json` saat berubah dan dipulihkan saat start.

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn open_three_close_active_selects_left_neighbor() {
    let mut r = TabRegistry::default();
    let a = r.open("https://a.test", "A");
    let b = r.open("https://b.test", "B");
    let c = r.open("https://c.test", "C");
    assert_eq!(r.active().unwrap().id, c);
    r.close(c);
    assert_eq!(r.active().unwrap().id, b);
    assert!(r.select(a));
    r.close(a);
    assert_eq!(r.active().unwrap().id, b);
    assert_eq!(r.tabs().len(), 1);
}

#[test]
fn closing_last_tab_leaves_no_active() {
    let mut r = TabRegistry::default();
    let a = r.open("https://a.test", "A");
    r.close(a);
    assert!(r.active().is_none());
    assert!(!r.select(a));
}

#[test]
fn session_roundtrip_keeps_order_active_and_next_id() {
    let mut r = TabRegistry::default();
    r.open("https://x.test", "X");
    let y = r.open("https://y.test", "Y");
    let mut back = TabRegistry::from_session(&r.to_session());
    assert_eq!(back.active().unwrap().id, y);
    assert!(back.open("https://z.test", "Z") > y);
}
```

- [ ] **Step 2: Run** → gagal kompilasi.
- [ ] **Step 3: Implementasi registri core**, lalu lapisan app dan `tabs.js` (render tombol tab, tombol `+`, tombol tutup, `invoke('tab_select', {id})`, `listen('tabsChanged', render)`).
- [ ] **Step 4: Verifikasi** — test PASS; manual: `cargo run -p app`, buka 3 tab, tutup 1, tab aktif sesuai test. `check.sh` hijau.
- [ ] **Step 5: Commit** — `feat(tabs): add tab registry and webview-backed tabs`

---

### Task 4: `bridge::eval` dan `BrowserPort` (P02-T4)

**Files:**
- Modify: `crates/agentic-core/src/agent/ports.rs`, `agent/mod.rs`
- Create: `app/src/bridge/mod.rs`, `app/src/bridge/eval.rs`, `app/src/bridge/browser.rs`, `app/src/selftest/mod.rs`, `app/src/selftest/eval_cases.rs`, `app/Cargo.toml` (dep `webkit2gtk`), `scripts/selftest.sh`
- Test: self-test app (`eval_cases.rs`)

**Interfaces:**
- Produces (core):
  - `pub type EvalFuture = Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>;`
  - `pub trait BrowserPort: Send + Sync { fn has_active_page(&self) -> bool; fn eval(&self, js: &str) -> EvalFuture; }`
- Produces (app):
  - `pub const EVAL_TIMEOUT: Duration = Duration::from_secs(10);`
  - `pub async fn eval(webview: &Webview, js: &str) -> Result<Value, String>` — `with_webview` → `platform.inner()` (`webkit2gtk::WebView`) → `evaluate_javascript(js, None, None, None::<&gio::Cancellable>, cb)`; `cb` mengubah `javascriptcore::Value` lewat `to_json(0)` ke `serde_json::Value` (`undefined` → `Value::Null`) dan mengirim lewat `tokio::sync::oneshot`; `glib::Error` → `Err(message)`; `tokio::time::timeout(EVAL_TIMEOUT)` habis → `Err("eval timed out")`.
  - `pub struct WebviewBrowser { app: AppHandle }` mengimplementasikan `BrowserPort` atas `active_webview`; tanpa tab aktif `eval` → `Err("No active tab.")`.
  - `app --self-test`: membuka jendela tersembunyi berisi tab fixture, menjalankan kasus, mencetak `PASS name`/`FAIL name: detail` per baris, keluar dengan kode 0 bila semua lolos, 1 bila ada yang gagal. `scripts/selftest.sh` = `cargo run -p app -- --self-test`. Self-test butuh sesi grafis, jadi tidak masuk `check.sh`.

- [ ] **Step 1: Tulis kasus self-test yang gagal** di `eval_cases.rs`:
  - `eval_arithmetic`: `eval("1+1") == json!(2)`
  - `eval_string`: `eval("'a'+'b'") == json!("ab")`
  - `eval_object`: `eval("({x:[1,2]})") == json!({"x":[1,2]})`
  - `eval_throw_is_err`: `eval("throw new Error('boom')")` → `Err` yang memuat `boom`
  - `eval_timeout_is_err`: `eval_with_timeout(webview, "const t=Date.now();while(Date.now()-t<500){}", Duration::from_millis(50))` → `Err("eval timed out")`; lalu `eval("1")` di webview yang sama tetap `Ok(1)` (webview pulih).
- [ ] **Step 2: Run** `bash scripts/selftest.sh` → gagal (belum ada mode self-test).
- [ ] **Step 3: Implementasi** sesuai Interfaces; `eval` publik memanggil `eval_with_timeout(.., EVAL_TIMEOUT)`.
- [ ] **Step 4: Verifikasi** — `bash scripts/selftest.sh` mencetak 5 `PASS`, exit 0; `check.sh` hijau.
- [ ] **Step 5: Commit** — `feat(bridge): evaluate javascript in webkit tabs behind BrowserPort`

---

### Task 5: `CONTEXT_JS` dan `bridge::snapshot` (P02-T5)

**Files:**
- Create: `app/assets/js/context/refs.js`, `context/elements.js`, `context/page_state.js`, `context/main.js`, `app/src/bridge/context_js.rs`, `crates/agentic-core/src/agent/page_context.rs`, `app/ui/selftest/fixture.html`, `app/src/selftest/snapshot_cases.rs`
- Modify: `agent/mod.rs`
- Test: `crates/agentic-core/tests/page_context.rs` + self-test app

**Interfaces:**
- Produces (JS, port verbatim `agent.rs:267–363` dengan `data-slancar-ref` → `data-agentic-ref`):
  - `refs.js`: `agenticClearRefs(root)`, `agenticCollect(selector, limit, maxDepth)` → array node
  - `elements.js`: `agenticDescribe(el, ref)` → item atau `null` (filter ukuran/visibilitas, redaksi `[REDACTED]`, label 70), `agenticElements(nodes, limit)`
  - `page_state.js`: `agenticCanvases(limit)`, `agenticActive()`, `agenticPageText()` (redaksi `[REDACTED_TOKEN]`)
  - `main.js`: `agenticContext()` menyusun objek `{ready,url,title,viewport,active,canvases,fp,text,elements,scroll}` dan mengembalikan `JSON.stringify`
  - Konstanta JS bernama: `AGENTIC_MAX_ELEMENTS = 120`, `AGENTIC_MAX_CANDIDATES = 160`, `AGENTIC_MAX_SHADOW_DEPTH = 4`, `AGENTIC_MAX_CANVASES = 6`, `AGENTIC_MIN_CANVAS = 60`, `AGENTIC_TEXT_LIMIT = 2400`, `AGENTIC_LABEL_LIMIT = 70`, `AGENTIC_FP_TEXT = 120`
- Produces (Rust):
  - `pub const CONTEXT_JS: &str` di `app/src/bridge/context_js.rs` = `concat!("(function(){", include_str!(refs), include_str!(elements), include_str!(page_state), include_str!(main), "return agenticContext();})()")`
  - core `pub fn page_context_message(raw: &str) -> Value` → `{"role":"user","content":"<untrusted_page>\nPage context: {raw}\n</untrusted_page>"}`
  - core `pub fn page_fingerprint(raw: &str) -> Option<String>` → field `fp` dari JSON raw

- [ ] **Step 1: Tulis test core yang gagal**

```rust
#[test]
fn page_context_wraps_raw_snapshot_in_untrusted_fence() {
    let msg = page_context_message(r#"{"url":"https://e.dev"}"#);
    assert_eq!(msg["role"], "user");
    assert_eq!(msg["content"], "<untrusted_page>\nPage context: {\"url\":\"https://e.dev\"}\n</untrusted_page>");
}

#[test]
fn fingerprint_reads_fp_or_none() {
    assert_eq!(page_fingerprint(r#"{"fp":"u|1|2|input|hi"}"#).as_deref(), Some("u|1|2|input|hi"));
    assert_eq!(page_fingerprint("not json"), None);
}
```

- [ ] **Step 2: Tulis kasus self-test yang gagal** terhadap `fixture.html` (form login dengan `input[type=password]` bervalue `hunter2`, input `name="otp"`, tombol, link, satu elemen custom dengan shadow root berisi tombol, canvas 200×200, teks berisi `sk-abcdefghijklmnop1234`, satu tombol `display:none`):
  - `snapshot_has_refs`: setiap item `elements` punya `ref` `eN` dan elemen DOM-nya punya `data-agentic-ref` sama
  - `snapshot_redacts_password`: item password ber-`label` `[REDACTED]`, `hunter2` tidak muncul di seluruh string snapshot (C13)
  - `snapshot_redacts_tokens`: `sk-abcdefghijklmnop1234` tidak muncul, `[REDACTED_TOKEN]` muncul
  - `snapshot_reaches_shadow_dom`: tombol di shadow root ada di `elements`
  - `snapshot_skips_hidden`: tombol `display:none` tidak ada
  - `snapshot_counts_canvas`: `canvases.length == 1`
  - `fingerprint_stable`: dua snapshot berturut-turut tanpa perubahan DOM menghasilkan `fp` sama; refs lama dibersihkan (jumlah `[data-agentic-ref]` sama dengan `elements.length`)
- [ ] **Step 3: Run** test core dan `scripts/selftest.sh` → gagal.
- [ ] **Step 4: Implementasi** JS dan Rust sesuai Interfaces. Tidak ada komentar di file JS.
- [ ] **Step 5: Verifikasi** — test core PASS, self-test semua PASS, `check.sh` hijau.
- [ ] **Step 6: Commit** — `feat(bridge): port page context snapshot script and untrusted fence`

---

### Task 6: Ticker, IPC, `AgentUi`, advance dengan snapshot (P02-T6)

**Files:**
- Create: `crates/agentic-core/src/agent/stream_buffer.rs`, `agent/control.rs`, `agent/page_llm.rs`, `app/src/agent_host/mod.rs`, `agent_host/ticker.rs`, `agent_host/panel_ui.rs`, `agent_host/ops.rs`, `agent_host/hydrate.rs`, `app/src/agent_host/executor.rs`
- Modify: `agent/llm_bridge.rs` (pakai `StreamBuffer`), `agent/advance.rs`, `agent/ports.rs`, `agent/completion.rs`, `agent/dispatch.rs`, `agent/mod.rs`
- Test: `crates/agentic-core/tests/agent_control.rs`, `tests/agent_stream.rs`, `tests/agent_page_llm.rs`

**Interfaces:**
- Consumes: `BrowserPort` (Task 4), `page_context_message`, `page_fingerprint` (Task 5), `load_settings` (Task 2), `LlmClient`, `probe_capabilities`, `apply_capabilities` (Plan 01).
- Produces (core):
  - `pub struct StreamBuffer { pub reasoning: String, pub content: String, pub dirty: bool }`; `pub type StreamSink = Arc<Mutex<StreamBuffer>>`; `fn push(&mut self, chunk: Chunk)` memangkas tiap kanal di atas `STREAM_CHANNEL_MAX = 8000` ke `STREAM_CHANNEL_KEEP = 4000` karakter terakhir (di batas karakter); `fn take_if_dirty(&mut self) -> Option<(String, String)>`; `fn clear(&mut self)`.
  - `LlmPort` tambah `fn ready(&self) -> Result<(), String> { Ok(()) }` (default) dan `fn begin_step(&self, step: u32) {}` (default). `advance` memanggil `ready()` sebelum menaikkan `step`; `Err(msg)` → `running = false`, `pending_at = None`, log `msg`, status `Stopped`. Setelah `step += 1`, `advance` memanggil `begin_step(step)`.
  - `pub struct PageAwareLlm { inner: LlmBridge, browser: Arc<dyn BrowserPort>, context_js: &'static str, last_fingerprint: Arc<Mutex<String>> }` mengimplementasikan `LlmPort`: `ready` → `Err("No active tab.")` bila `!has_active_page()`; `begin_step` mengosongkan stream buffer; `start` men-spawn task: `browser.eval(context_js)`, raw = string hasil atau `""` bila gagal, simpan fingerprint, dorong `page_context_message(raw)` ke salinan `messages`, lalu jalankan `LlmBridge::run(messages, slot)` (refaktor isi `start` lama jadi `async fn run`).
  - `pub const NO_ACTIVE_TAB: &str = "No active tab.";`
  - `AgentUi` tambah `fn stream_notice(&self, text: &str) {}` (default) dipakai `begin_step` untuk `Step N — Inspecting page & planning…` lewat `agentStream(notice, "")`.
  - Kontrol run di `control.rs` pada `AgentRuntime`: `fn chat(&mut self, system_prompt: &str, text: &str, now: Instant)` (kosong → abaikan; ada `question` → dorong `User answer: {text}`, `running = true`, `pending_at = now`, log `▶ {text}`, status `Running`; selain itu `start` + log `▶ {text}`), `fn pause(&mut self)`, `fn resume(&mut self, now: Instant)`, `fn toggle_pause(&mut self, now: Instant)`, `fn stop(&mut self)` (bila ada yang aktif: reset state seperti `start` tanpa pesan, `reply` diganti slot baru, log `■ Stopped.`, status `Stopped`). Teks persis dari bagian Global Constraints.
  - `ActionOutcome::Wait { observation: String, delay: Duration }` → dorong observasi, `pending_at = now + delay`.
  - `fn hydrate_payload(&self) -> Value` di core: `{status, running, paused, question, milestones: [], cycle: 1, pending: null}`; `AgentState` menyimpan `status_text` yang diisi setiap `ui.status`.
- Produces (app):
  - `PanelUi` (`AgentUi`) mengirim event Tauri ke webview `agent`: `agentLog(line)`, `agentStatus(text)`, `agentStream({think, content})`, `agentHydrate(payload)`.
  - Perintah Tauri tunggal `agent_op(payload: Value)` mencocokkan `payload["op"]`: `agentChat {text}`, `agentAllow`, `agentAlways`, `agentDeny` (gerbang approval baru ada di P04-T2; sampai itu op ini hanya membalas `agentHydrate`), `agentStop`, `agentPauseToggle`, `agentLayout {mode: "side"|"full"}`, `agentReady` (kirim hydrate). Op lain dibalas hydrate tanpa efek.
  - Ticker: dua `tokio::time::interval` (`TICK_INTERVAL`, `STREAM_FLUSH_INTERVAL`) di `tauri::async_runtime::spawn`; tick memanggil `runtime.tick(Instant::now())` lalu kirim hydrate bila `running/paused/status` berubah; flush memanggil `take_if_dirty` dan emit `agentStream`.
  - `PageExecutor` (`ActionExecutor`) sementara: aksi apa pun → `Continue { observation: "Unsupported action: <name>" }` (diganti di Task 8).
  - Saat start app: `load_settings`, lalu `probe_capabilities` untuk model yang `model`-nya kosong, isi `model` dengan id pertama dan `apply_capabilities`; gagal → log `No AI models configured. Open Settings → AI models.` saat chat.
  - System prompt sementara `BOOTSTRAP_SYSTEM_PROMPT` di `app/src/agent_host/mod.rs`: satu kalimat bahwa agent menyetir browser AISemut_Agentic dan memakai tool yang tersedia. Diganti prompt Mochi verbatim di P04-T6.

- [ ] **Step 1: Tulis test core yang gagal**

```rust
#[test]
fn stream_buffer_trims_each_channel_to_last_4000() {
    let mut b = StreamBuffer::default();
    b.push(Chunk::Reasoning("a".repeat(8001)));
    b.push(Chunk::Content("c".into()));
    let (think, content) = b.take_if_dirty().unwrap();
    assert_eq!(think.len(), 4000);
    assert_eq!(content, "c");
    assert!(b.take_if_dirty().is_none());
}
```

Test lain di `agent_control.rs` dan `agent_page_llm.rs` memakai fake dari `tests/support/fakes.rs` (tambah `FakeBrowser { active: bool, result: Result<Value, String> }` dan `FakeLlm` yang mencatat `messages` yang diterima). Assertion kunci:
  - `advance_stops_without_active_page`: `FakeBrowser{active:false}` → setelah tick, `!state.running`, `!state.llm_in_flight`, log berisi `No active tab.`.
  - `failed_snapshot_sends_empty_context`: `result: Err(..)` → pesan terakhir yang diterima LLM berisi `Page context: \n</untrusted_page>`.
  - `snapshot_goes_to_llm_copy_not_state_messages`: `state.messages.len()` tidak bertambah oleh snapshot; LLM menerima satu pesan lebih banyak dari `state.messages`; `last_fingerprint` terisi `fp`.
  - `pause_then_resume_schedules_next_step`: log `⏸ Paused by user — click Resume to continue.` lalu `▶ Melanjutkan eksekusi agent…`, `pending_at == Some(now)`.
  - `chat_answers_pending_question`: `question = Some(..)` → pesan terakhir `User answer: ok`, `question` kosong, `running`.
  - `reply_after_stop_is_dropped`: start → tick (LLM start, slot lama dipegang fake) → `stop()` → fake mengisi slot lama dengan tool call `navigate` → tick → executor tidak dipanggil, log `■ Stopped.` tepat sekali.
  - `navigate_wait_outcome_delays_next_step_by_delay`: outcome `Wait{delay: 2500ms}` → `pending_at == now + 2500ms`.

- [ ] **Step 2: Run** `cargo test -p agentic-core` → gagal.
- [ ] **Step 3: Implementasi core**, lalu `agent_host` di app.
- [ ] **Step 4: Verifikasi** — test core PASS, `check.sh` hijau; manual live: `AGENTIC_API_KEY=... cargo run -p app`, kirim "halo" lewat konsol panel `invoke('agent_op',{payload:{op:'agentChat',text:'halo'}})` (UI penuh baru di Task 7), event `agentStream` dan `agentLog` terlihat di devtools panel.
- [ ] **Step 5: Commit** — `feat(agent): stream page snapshots to the llm and drive runs from a tauri ticker`

---

### Task 7: Panel UI (P02-T7)

**Files:**
- Create: `app/ui/agent.html`, `app/ui/css/base.css`, `css/chat.css`, `css/steps.css`, `css/approval.css`, `css/composer.css`, `css/output.css`, `app/ui/js/ipc.js`, `js/markdown.js`, `js/bubbles.js`, `js/steps.js`, `js/stream.js`, `js/log.js`, `js/status.js`, `js/approval.js`, `js/question.js`, `js/hydrate.js`, `js/composer.js`, `js/layout.js`, `js/output_pane.js`
- Modify: `app/src/window/mod.rs` (terapkan `PanelMode`), `agent_host/ops.rs` (`agentLayout`)

**Interfaces:**
- Consumes: event dan op Task 6.
- Produces:
  - `ipc.js`: `const send = o => window.__TAURI__.core.invoke('agent_op', { payload: o });` pengganti `window.webkit.messageHandlers.slancar.postMessage`; `listen` untuk `agentLog`, `agentStatus`, `agentStream`, `agentHydrate` yang memanggil `window.agentLog(line)`, `window.agentStatus(text)`, `window.agentStream(think, content)`, `window.agentHydrate(state)`; kirim `{op:'agentReady'}` saat `DOMContentLoaded`.
  - Fungsi global sama nama dan perilaku dengan `ui_agent.html`: `agentLog`, `agentStream`, `agentStatus`, `agentHydrate`, `agentApproval`, `agentApprovalHide`, `agentOutput` (kerangka panel output, dipakai penuh di P08-T6).
  - Blok reasoning: `agentStream(think, content)` menampilkan reasoning di baris `Thinking` terpisah dari konten `Streaming`, persis logika `ui_agent.html:1098–1145`.
  - Tombol layout `Full Tab`/`Side` mengirim `{op:'agentLayout', mode}`; app memanggil `compute_layout` dengan `PanelMode` baru, menyembunyikan webview tab saat `Full`.
  - CSS port dari `ui_agent.html:1–398` dibagi per area; HTML dari 398–488; JS dari 489–1634. Fitur panel yang bergantung Plan lain (memory, history, threads, models menu, mention `@tab`) tetap dipasang markup dan handler-nya, op-nya dibalas hydrate tanpa efek sampai plan pemiliknya.
  - Teks "Mochi needs your input" diganti "Agent needs your input"; semua teks lain verbatim.

- [ ] **Step 1: Tulis kasus self-test yang gagal** `panel_renders_log_stream_status` di `app/src/selftest/panel_cases.rs` yang memuat `agent.html` di webview tersembunyi, memanggil `agentLog('▶ halo')`, `agentStream('pikir','')`, `agentStatus('Running')`, `agentLog('✅ selesai')`, lalu `eval` menghitung `.bubble` (2), `.sline.live` (0 setelah log akhir), teks status `Running`.
- [ ] **Step 2: Run** `scripts/selftest.sh` → gagal.
- [ ] **Step 3: Port** HTML/CSS/JS sesuai pembagian; setiap file di bawah 200 baris, tanpa komentar.
- [ ] **Step 4: Verifikasi** — self-test PASS; manual: kirim chat ke Qwen dari panel, lihat blok Thinking, log langkah, status; tombol Full Tab membuka-tutup layout. `check.sh` hijau.
- [ ] **Step 5: Commit** — `feat(ui): port mochi agent panel with stream, log, approval, and full-tab layout`

---

### Task 8: Smoke ujung ke ujung (P02-T8)

**Files:**
- Modify: `app/src/agent_host/executor.rs`, `agent_host/mod.rs` (skema tool `navigate` dan `done` di `ChatRequest.tools`)
- Create: `app/src/agent_host/minimal_tools.rs`
- Test: `crates/agentic-core/tests/agent_loop.rs` sudah mencakup alur; tambah `app/tests/executor.rs` untuk gerbang URL

**Interfaces:**
- Consumes: `open_tab`, `active_webview` (Task 3), `ActionOutcome::Wait` (Task 6).
- Produces:
  - `pub fn minimal_tools() -> Vec<Value>`: skema `navigate {url}` dan `done {summary}` dengan deskripsi verbatim dari `Slancar/crates/slancar-core/src/agent_tools.rs` ("Slancar" → "AISemut_Agentic"). Diganti 91 skema di P03-T1.
  - `pub fn is_web_url(url: &str) -> bool` (hanya `http://`/`https://`, case-insensitive).
  - `PageExecutor::execute`: `navigate` tanpa `url` → log `navigate action without url.` dan `Continue{observation: "navigate action without url."}`; URL bukan web → log `URL rejected (http/https only).` dan `Continue` serupa; valid → log `→ navigate {url}`, navigasi webview aktif (buka tab baru bila tidak ada), `Wait{observation: "navigated to {url}", delay: NAVIGATE_SETTLE = 2500ms}`. `done` → `Done{summary}` dengan default `selesai`.

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn only_http_and_https_are_web_urls() {
    assert!(is_web_url("https://example.com"));
    assert!(is_web_url("HTTP://example.com"));
    assert!(!is_web_url("javascript:alert(1)"));
    assert!(!is_web_url("file:///etc/passwd"));
    assert!(!is_web_url("example.com"));
}
```

- [ ] **Step 2: Run** `cargo test -p app --test executor` → gagal.
- [ ] **Step 3: Implementasi** sesuai Interfaces.
- [ ] **Step 4: Verifikasi live (cikal C01)** — `AGENTIC_API_KEY=... cargo run -p app`, ketik di panel "buka example.com". Expected: log `▶ buka example.com`, `→ navigate https://example.com`, tab menampilkan Example Domain, lalu `✅ ...`, status `Done`. Simpan log run ke `docs/evidence/p02-t8-c01.txt` (tanpa key). `check.sh` hijau, `scripts/selftest.sh` hijau.
- [ ] **Step 5: Commit** — `feat(app): run navigate and done live against qwen (C01 smoke)`
