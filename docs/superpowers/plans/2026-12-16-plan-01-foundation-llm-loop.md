# Plan 01 — Fondasi, Lapisan LLM, dan Loop Inti

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Membangun crate `agentic-core` yang berisi lapisan LLM lengkap ala Mochi (provider, SSE, klasifikasi error, circuit breaker, failover, slot) dan loop ReAct inti (state, tick, reply, dispatch) yang teruji dengan port palsu dan diuji live ke Qwen kroombox.

**Architecture:** Workspace Cargo di `Agentic/`. Rencana ini hanya membuat `crates/agentic-core`. Lapisan LLM async (`tokio` + `reqwest`), loop sinkron yang dipanggil per tick dengan `now: Instant` sebagai input, sehingga bisa diuji deterministik. Request LLM berjalan di task terpisah dan menaruh hasilnya di `ReplySlot` (padanan `Arc<Mutex<Option<Reply>>>` Mochi).

**Tech Stack:** Rust edition 2024, `tokio`, `reqwest` (fitur `stream`, `json`, `rustls-tls`), `futures-util`, `serde`, `serde_json`, `thiserror`; dev: `wiremock`, `tokio` (`macros`, `rt-multi-thread`, `test-util`).

**Spec:** `docs/superpowers/specs/2026-12-16-aisemut-agentic-design.md`

**Rencana berikutnya (di luar rencana ini):** 02 shell Tauri + bridge browser + snapshot, 03 tool browser/navigasi/visual, 04 approval/guard/handoff/checkpoint/hygiene konteks/prompt, 05 memory + skill, 06 MCP, 07 file/sandbox/net/kode, 08 desktop/OCR/export/render/output pane, 09 harness/scheduler/delegate/integrasi, 10 matrix C01–C31 live.

## Global Constraints

- Nol komentar di semua file: tidak ada `//`, `///`, `//!`, `/* */`, `#` di TOML, `<!-- -->`. Nama yang jelas menggantikan komentar.
- Setiap file kode di bawah 200 baris. Test boleh di file `tests/*.rs` terpisah, juga di bawah 200 baris per file.
- Tanpa magic number atau string: semua nilai dari spec jadi `const` bernama.
- Tanpa dead code, import tak terpakai, atau debug output. `cargo clippy -- -D warnings` harus bersih.
- Format standar `rustfmt` default.
- Repo Slancar read-only, hanya dibaca sebagai referensi.
- API key tidak pernah muncul di log, `Debug`, pesan error, atau file yang di-commit.
- Path data XDG: data `~/.local/share/aisemut-agentic`, config `~/.config/aisemut-agentic`.
- Nilai Mochi yang dipertahankan: `temperature` 0.2, `tool_choice` `"auto"`, timeout request 120 dtk, breaker 300 dtk (permanen) dan 120 dtk (3 transient), tick 500 ms, flush stream 100 ms, watchdog lebih dari 20 tick, retry model maks 3 dengan jeda `2^min(n,3)` dtk, retry JSON maks 2.

## Review Focus

1. **Argumen tool_call terpecah di banyak chunk SSE**, termasuk nama tool yang datang bertahap: hasil akhir harus satu `ToolCall` utuh dengan argumen JSON valid. Diuji di Task 5.
2. **Server membalas 401 (key salah)**: model ditandai permanen, breaker terbuka 300 dtk, model berikutnya dicoba, dan pesan akhir berisi label model, bukan key. Diuji di Task 6.
3. **Model menjawab prosa tanpa JSON tiga kali berturut-turut**: dua kali diminta ulang, ketiga kalinya run berhenti dengan log jelas. Diuji di Task 10.
4. **Endpoint tidak terjangkau** (Tailscale mati, port tertutup): error `All models failed — <label>: ...` keluar cepat tanpa menggantung, run masuk retry bertahap lalu pause. Diuji di Task 6 dan Task 10.
5. **Request LLM lebih lama dari 10 detik**: watchdog tidak memicu request kedua. Diuji di Task 11.

---

### Task 1: Bootstrap workspace dan pemeriksa aturan

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `rust-toolchain.toml`, `crates/agentic-core/Cargo.toml`, `crates/agentic-core/src/lib.rs`, `scripts/check.sh`
- Commit: `docs/` yang sudah ada

**Interfaces:**
- Produces: crate `agentic_core` dengan modul publik `llm`, `agent`, `tools` (kosong dulu); skrip `scripts/check.sh` yang dipakai di setiap task.

- [x] **Step 1: Pasang toolchain (dijalankan user, butuh sudo)**

```bash
sudo apt install -y build-essential pkg-config libssl-dev curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
```

Expected: `~/.cargo/bin/cargo --version` menampilkan versi stabil.

- [x] **Step 2: `git init` di `Agentic/`, buat branch `main`, tulis `.gitignore` berisi `target/`, `*.secrets`, `.env`**

- [x] **Step 3: Buat workspace**

`Cargo.toml` root: `[workspace]` dengan `members = ["crates/agentic-core"]`, `resolver = "3"`, dan `[workspace.package] edition = "2024"`. `rust-toolchain.toml`: channel `stable`, komponen `rustfmt`, `clippy`.

- [x] **Step 4: Tulis `scripts/check.sh`**

Skrip bash `set -euo pipefail` yang menjalankan berurutan dan gagal bila salah satu gagal:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. Setiap file `*.rs`, `*.js`, `*.ts`, `*.html`, `*.css`, `*.sh` di luar `target/` dan `docs/` harus kurang dari 200 baris; cetak nama file yang melanggar.
5. `grep -rnE '^\s*(//|/\*|\*/)' --include='*.rs' crates` harus kosong; begitu juga `^\s*#` di `*.toml` dan `<!--` di `*.html`/`*.md`.

- [x] **Step 5: Jalankan `bash scripts/check.sh`**

Expected: semua lolos (crate masih kosong).

- [x] **Step 6: Commit**

```bash
git add -A
git commit -m "chore: bootstrap workspace, agentic-core crate, and rule checker"
```

---

### Task 2: ModelSpec, daftar provider, reasoning effort

**Files:**
- Create: `crates/agentic-core/src/llm/mod.rs`, `llm/model_spec.rs`, `llm/providers.rs`, `llm/reasoning.rs`
- Test: `crates/agentic-core/tests/llm_model_spec.rs`

**Interfaces:**
- Produces:
  - `pub struct ModelSpec { pub label: String, pub base_url: String, pub model: String, pub api_key: String, pub context_tokens: u32, pub vision: bool, pub tags: String }` dengan `Clone`, `Default`, `Serialize`, `Deserialize`, dan `Debug` manual yang menampilkan `api_key` sebagai `"[REDACTED]"`.
  - `impl ModelSpec { pub fn parse_line(line: &str) -> Option<Self>; pub fn effective_context(&self) -> u32; pub fn effective_vision(&self) -> bool; pub fn matches_label(&self, label: &str) -> bool; pub fn key(&self) -> String }`
  - `pub struct Provider { pub id: &'static str, pub label: &'static str, pub base_url: &'static str, pub needs_key: bool }` dan `pub const PROVIDERS: &[Provider]`
  - `pub fn reasoning_effort(spec: &ModelSpec, global_override: Option<&'static str>) -> Option<&'static str>`

- [x] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn providers_match_mochi() {
    let ids: Vec<_> = PROVIDERS.iter().map(|p| p.id).collect();
    assert_eq!(ids, ["openai","openrouter","groq","deepseek","mistral","xai","together","fireworks","gemini","ollama","lmstudio","custom"]);
    assert_eq!(provider("ollama").base_url, "http://127.0.0.1:11434/v1");
    assert_eq!(provider("lmstudio").base_url, "http://127.0.0.1:1234/v1");
    assert!(!provider("ollama").needs_key);
}

#[test]
fn parse_line_reads_label_url_model_key_context_vision() {
    let spec = ModelSpec::parse_line("Qwen | http://h:8090/v1 | qwen4 | k | 262144 | vision").unwrap();
    assert_eq!(spec.context_tokens, 262_144);
    assert!(spec.vision);
    assert!(ModelSpec::parse_line("a | | m").is_none());
}

#[test]
fn debug_never_prints_api_key() {
    let spec = ModelSpec { api_key: "kb-q4-secret".into(), ..Default::default() };
    assert!(!format!("{spec:?}").contains("kb-q4-secret"));
}

#[test]
fn key_trims_trailing_slash() {
    let spec = ModelSpec { base_url: "http://h/v1/".into(), model: "m".into(), ..Default::default() };
    assert_eq!(spec.key(), "http://h/v1|m");
}

#[test]
fn reasoning_effort_is_opt_in_from_tags() {
    let mk = |tags: &str| ModelSpec { tags: tags.into(), ..Default::default() };
    assert_eq!(reasoning_effort(&mk(""), None), None);
    assert_eq!(reasoning_effort(&mk("coding,effort=high"), None), Some("high"));
    assert_eq!(reasoning_effort(&mk("reasoning=MEDIUM"), None), Some("medium"));
    assert_eq!(reasoning_effort(&mk("effort=med"), None), Some("medium"));
    assert_eq!(reasoning_effort(&mk("effort=bogus"), None), None);
    assert_eq!(reasoning_effort(&mk(""), Some("low")), Some("low"));
}
```

Test helper `provider(id)` mencari di `PROVIDERS`. Tambahkan juga test `effective_context` dan `effective_vision` dengan nilai persis dari `Slancar/crates/slancar-core/src/settings.rs:209-260` (salin aturan substring model dan angka default-nya).

- [x] **Step 2: Jalankan `cargo test -p agentic-core --test llm_model_spec`**, expected FAIL (modul belum ada).

- [x] **Step 3: Implementasi**

Salin aturan dari `Slancar/crates/slancar-core/src/ai.rs:26-107` (provider) dan `ai.rs:613-636` (reasoning effort, kini `global_override` dioper sebagai parameter, bukan global static). `parse_line`: pisah `|`, trim, minimal 3 bagian non-kosong, bagian 4 `context_tokens`, bagian 5 `vision` bernilai true untuk `1|true|yes|vision`. Label `custom` memakai `"Custom"` tanpa elipsis.

- [x] **Step 4: Jalankan test**, expected PASS. Jalankan `bash scripts/check.sh`, expected lolos.

- [x] **Step 5: Commit** `feat(llm): add model spec, provider list, and reasoning effort`

---

### Task 3: Klasifikasi error dan circuit breaker

**Files:**
- Create: `llm/error_kind.rs`, `llm/breaker.rs`
- Test: `tests/llm_errors.rs`

**Interfaces:**
- Produces:
  - `pub enum ErrorKind { Transient, ContextLimit, ToolsUnsupported, PermanentModel, BadRequest }` (`Copy`, `Eq`, `Debug`)
  - `pub fn classify_error(http_status: u16, message: &str) -> ErrorKind`
  - `pub fn is_context_or_limit_error(message: &str) -> bool`
  - `pub struct LlmError { pub message: String, pub kind: ErrorKind }`
  - `pub struct CircuitBreaker` dengan `new()`, `is_open(&self, key: &str, now: Instant) -> bool`, `record_success(&mut self, key: &str)`, `record_failure(&mut self, key: &str, kind: ErrorKind, now: Instant)`, `mark_tools_unsupported(&mut self, key: &str)`, `supports_tools(&self, key: &str) -> bool`
  - Konstanta: `PERMANENT_COOLDOWN = Duration::from_secs(300)`, `TRANSIENT_COOLDOWN = Duration::from_secs(120)`, `TRANSIENT_FAILURE_THRESHOLD: u32 = 3`

- [x] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn classifies_like_mochi() {
    assert_eq!(classify_error(413, ""), ErrorKind::ContextLimit);
    assert_eq!(classify_error(400, "maximum context length exceeded"), ErrorKind::ContextLimit);
    assert_eq!(classify_error(400, "tool_choice is not supported"), ErrorKind::ToolsUnsupported);
    assert_eq!(classify_error(401, "Invalid API Key"), ErrorKind::PermanentModel);
    assert_eq!(classify_error(0, "model_not_found"), ErrorKind::PermanentModel);
    assert_eq!(classify_error(503, ""), ErrorKind::Transient);
    assert_eq!(classify_error(0, "connection reset by peer"), ErrorKind::Transient);
    assert_eq!(classify_error(422, "bad field"), ErrorKind::BadRequest);
    assert_eq!(classify_error(0, "weird"), ErrorKind::Transient);
}

#[test]
fn context_or_limit_matches_rate_limits_too() {
    assert!(is_context_or_limit_error("HTTP 429 rate limit"));
    assert!(is_context_or_limit_error("max_tokens exceeded"));
    assert!(!is_context_or_limit_error("invalid api key"));
}

#[test]
fn permanent_failure_opens_for_300_seconds() {
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    breaker.record_failure("k", ErrorKind::PermanentModel, now);
    assert!(breaker.is_open("k", now + Duration::from_secs(299)));
    assert!(!breaker.is_open("k", now + Duration::from_secs(300)));
}

#[test]
fn third_transient_failure_opens_for_120_seconds() {
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    breaker.record_failure("k", ErrorKind::Transient, now);
    breaker.record_failure("k", ErrorKind::Transient, now);
    assert!(!breaker.is_open("k", now));
    breaker.record_failure("k", ErrorKind::Transient, now);
    assert!(breaker.is_open("k", now + Duration::from_secs(119)));
    breaker.record_success("k");
    assert!(!breaker.is_open("k", now));
}
```

- [x] **Step 2: Jalankan**, expected FAIL.
- [x] **Step 3: Implementasi** dengan urutan pengecekan dan daftar substring persis dari `Slancar/crates/slancar-core/src/ai.rs:302-357` dan `ai.rs:945-960`. Daftar substring jadi `const` array bernama per kategori (`CONTEXT_LIMIT_MARKERS`, dst.). Breaker memakai `HashMap<String, CircuitState>` milik struct, bukan static global, supaya bisa diuji; satu instance dibagi lewat `Arc<Mutex<_>>` di Task 6.
- [x] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [x] **Step 5: Commit** `feat(llm): classify provider errors and add circuit breaker`

---

### Task 4: Urutan percobaan dan routing model

**Files:**
- Create: `llm/switch_mode.rs`, `llm/attempt_order.rs`, `llm/route.rs`
- Test: `tests/llm_routing.rs`

**Interfaces:**
- Consumes: `ModelSpec`, `CircuitBreaker` (Task 2, 3)
- Produces:
  - `pub enum SwitchMode { PriorityRoundRobin, RoundRobin, Priority }` dengan `pub fn parse(raw: &str) -> Self` (`"round_robin"`, `"priority"`, lainnya `PriorityRoundRobin`)
  - `pub struct RoundRobinCursor(AtomicUsize)` dengan `next(&self) -> usize`
  - `pub fn build_attempt_order(models: &[ModelSpec], priority_count: usize, mode: SwitchMode, breaker: &CircuitBreaker, cursor: &RoundRobinCursor, now: Instant) -> Vec<usize>`
  - `pub fn route_models(models: &[ModelSpec], messages: &[Value], auxiliary_label: &str) -> Vec<ModelSpec>`
  - `pub fn messages_need_vision(messages: &[Value]) -> bool`
  - Konstanta `MIN_CONTEXT_TOKENS: u32 = 8_000`, `CHARS_PER_TOKEN: u32 = 4`

- [x] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn priority_keeps_declared_order() {
    let order = build_attempt_order(&three_models(), 0, SwitchMode::Priority, &CircuitBreaker::new(), &RoundRobinCursor::default(), Instant::now());
    assert_eq!(order, [0, 1, 2]);
}

#[test]
fn priority_round_robin_rotates_only_the_tail() {
    let cursor = RoundRobinCursor::default();
    let models = three_models();
    let first = build_attempt_order(&models, 1, SwitchMode::PriorityRoundRobin, &CircuitBreaker::new(), &cursor, Instant::now());
    let second = build_attempt_order(&models, 1, SwitchMode::PriorityRoundRobin, &CircuitBreaker::new(), &cursor, Instant::now());
    assert_eq!(first, [0, 1, 2]);
    assert_eq!(second, [0, 2, 1]);
}

#[test]
fn open_circuits_are_skipped_unless_all_open() {
    let models = three_models();
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    breaker.record_failure(&models[0].key(), ErrorKind::PermanentModel, now);
    assert_eq!(build_attempt_order(&models, 0, SwitchMode::Priority, &breaker, &RoundRobinCursor::default(), now), [1, 2]);
    for m in &models { breaker.record_failure(&m.key(), ErrorKind::PermanentModel, now); }
    assert_eq!(build_attempt_order(&models, 0, SwitchMode::Priority, &breaker, &RoundRobinCursor::default(), now), [0, 1, 2]);
}

#[test]
fn image_messages_prefer_vision_models() {
    let messages = vec![json!({"role":"user","content":[{"type":"image_url","image_url":{"url":"data:image/png;base64,AA"}}]})];
    assert!(messages_need_vision(&messages));
    let routed = route_models(&[text_model("a"), vision_model("b")], &messages, "");
    assert_eq!(routed[0].label, "b");
}

#[test]
fn auxiliary_label_wins_for_images() {
    let messages = vec![json!({"role":"user","content":"data:image/png;base64,AA"})];
    let routed = route_models(&[vision_model("a"), vision_model("aux")], &messages, "aux");
    assert_eq!(routed[0].label, "aux");
}
```

Helper `three_models`, `text_model`, `vision_model` didefinisikan di file test.

- [x] **Step 2: Jalankan**, expected FAIL.
- [x] **Step 3: Implementasi** mengikuti `ai.rs:359-451`. Kunci sort routing: `(aux_first, vision_ok, context_ok)` dengan sort stabil; kebutuhan konteks `panjang JSON messages / 4` minimal `MIN_CONTEXT_TOKENS`.
- [x] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [x] **Step 5: Commit** `feat(llm): add attempt ordering and vision/context routing`

---

### Task 5: Payload, akumulator SSE, dan parser tool call non-stream

**Files:**
- Create: `llm/payload.rs`, `llm/chunk.rs`, `llm/chat_reply.rs`, `llm/sse_accumulator.rs`, `llm/tool_call_parse.rs`
- Test: `tests/llm_sse.rs`

**Interfaces:**
- Consumes: `ModelSpec`, `reasoning_effort`, `LlmError`, `classify_error`
- Produces:
  - `pub struct ToolCall { pub id: String, pub name: String, pub arguments: Value }` (`Clone`, `Debug`, `Serialize`, `Deserialize`, `PartialEq`)
  - `pub struct ChatReply { pub content: String, pub reasoning: String, pub tool_calls: Vec<ToolCall>, pub model: String, pub used_native_tools: bool, pub input_tokens: u64, pub output_tokens: u64, pub cached_tokens: u64 }`
  - `pub enum Chunk { Reasoning(String), Content(String) }`
  - `pub fn build_payload(spec: &ModelSpec, messages: &[Value], tools: &[Value], stream: bool, global_effort: Option<&'static str>) -> Value`
  - `pub struct SseAccumulator` dengan `new(model_label: String)`, `feed_line(&mut self, line: &str) -> Result<Vec<Chunk>, LlmError>`, `finish(self, transport_ok: bool) -> Result<ChatReply, LlmError>`
  - `pub fn parse_message_tool_calls(message: &Value) -> Vec<ToolCall>`
  - Konstanta `TEMPERATURE: f64 = 0.2`, `TOOL_CHOICE_AUTO: &str = "auto"`

- [x] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn payload_adds_tools_only_when_present() {
    let spec = ModelSpec { model: "m".into(), ..Default::default() };
    let bare = build_payload(&spec, &[], &[], true, None);
    assert_eq!(bare["temperature"], 0.2);
    assert_eq!(bare["stream"], true);
    assert!(bare.get("tools").is_none());
    let with_tools = build_payload(&spec, &[], &[json!({"type":"function"})], false, Some("high"));
    assert_eq!(with_tools["tool_choice"], "auto");
    assert_eq!(with_tools["reasoning_effort"], "high");
}

#[test]
fn split_tool_call_arguments_are_reassembled() {
    let mut acc = SseAccumulator::new("Qwen".into());
    for line in [
        r#"data: {"choices":[{"delta":{"reasoning_content":"thinking"}}]}"#,
        r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"abc","function":{"name":"navi","arguments":"{\"url\":"}}]}}]}"#,
        r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"name":"gate","arguments":"\"https://example.com\"}"}}]}}]}"#,
        r#"data: {"choices":[],"usage":{"prompt_tokens":181,"completion_tokens":54,"prompt_tokens_details":{"cached_tokens":7}}}"#,
        "data: [DONE]",
    ] { acc.feed_line(line).unwrap(); }
    let reply = acc.finish(true).unwrap();
    assert_eq!(reply.tool_calls, vec![ToolCall { id: "abc".into(), name: "navigate".into(), arguments: json!({"url":"https://example.com"}) }]);
    assert_eq!((reply.input_tokens, reply.output_tokens, reply.cached_tokens), (181, 54, 7));
    assert_eq!(reply.reasoning, "thinking");
}

#[test]
fn first_tool_name_emits_preparing_reasoning_chunk() {
    let mut acc = SseAccumulator::new("m".into());
    let chunks = acc.feed_line(r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"name":"click"}}]}}]}"#).unwrap();
    assert_eq!(chunks, vec![Chunk::Reasoning("Preparing tool click…\n".into())]);
}

#[test]
fn stream_error_object_is_classified() {
    let mut acc = SseAccumulator::new("m".into());
    let err = acc.feed_line(r#"data: {"error":{"message":"Invalid API Key"}}"#).unwrap_err();
    assert_eq!(err.kind, ErrorKind::PermanentModel);
}

#[test]
fn empty_stream_is_transient() {
    let err = SseAccumulator::new("m".into()).finish(true).unwrap_err();
    assert_eq!((err.message.as_str(), err.kind), ("empty stream", ErrorKind::Transient));
}

#[test]
fn non_stream_arguments_accept_string_or_object() {
    let msg = json!({"tool_calls":[
        {"id":"a","function":{"name":"click","arguments":"{\"ref\":\"e3\"}"}},
        {"function":{"name":"done","arguments":{"summary":"ok"}}},
        {"function":{"name":"  ","arguments":"{}"}}
    ]});
    let calls = parse_message_tool_calls(&msg);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].id, "call_1");
    assert_eq!(calls[1].arguments["summary"], "ok");
}
```

`Chunk` butuh `PartialEq` dan `Debug`.

- [x] **Step 2: Jalankan**, expected FAIL.
- [x] **Step 3: Implementasi** mengikuti `ai.rs:638-823`. Perbedaan disengaja dari Mochi: `reasoning_content` juga diakumulasi ke `ChatReply.reasoning` (untuk UI blok pemikiran, spec bagian 12), tetapi tidak dikirim ulang ke model. Akumulator memakai `BTreeMap<usize, PartialToolCall>`; id default `call_{index}`; argumen yang gagal di-parse menjadi `{}`.
- [x] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [x] **Step 5: Commit** `feat(llm): build payloads and accumulate SSE replies`

---

### Task 6: Transport HTTP, slot endpoint, dan klien failover

**Files:**
- Create: `llm/transport.rs`, `llm/endpoint_slots.rs`, `llm/client.rs`, `llm/failover.rs`
- Test: `tests/llm_client.rs`

**Interfaces:**
- Consumes: semua dari Task 2–5
- Produces:
  - `pub struct EndpointSlots` dengan `new()`, `set_capacity(&self, base_url: &str, slots: usize)`, `async fn acquire(&self, base_url: &str) -> OwnedSemaphorePermit` (default 1 slot per endpoint bila belum diset)
  - `pub struct LlmClient` dengan `new(http: reqwest::Client) -> Self`, field privat `breaker: Arc<Mutex<CircuitBreaker>>`, `cursor: RoundRobinCursor`, `slots: EndpointSlots`
  - `pub struct ChatRequest { pub models: Vec<ModelSpec>, pub priority_count: usize, pub mode: SwitchMode, pub messages: Vec<Value>, pub tools: Vec<Value>, pub auxiliary_label: String, pub global_effort: Option<&'static str> }`
  - `impl LlmClient { pub async fn chat_stream(&self, request: ChatRequest, on_chunk: impl FnMut(Chunk) + Send) -> Result<ChatReply, String> ; pub async fn chat(&self, request: ChatRequest) -> Result<ChatReply, String> ; pub fn slots(&self) -> &EndpointSlots }`
  - Konstanta `REQUEST_TIMEOUT = Duration::from_secs(120)`, `NO_MODELS_ERROR = "No AI models configured. Open Settings → AI models."`

- [x] **Step 1: Tulis test yang gagal dengan `wiremock`**

```rust
#[tokio::test]
async fn streams_tool_call_from_first_model() { }

#[tokio::test]
async fn unauthorized_model_is_skipped_and_breaker_opens() { }

#[tokio::test]
async fn tools_unsupported_retries_same_model_without_tools() { }

#[tokio::test]
async fn failed_stream_falls_back_to_non_stream_on_same_model() { }

#[tokio::test]
async fn bad_request_stops_failover_immediately() { }

#[tokio::test]
async fn unreachable_endpoint_reports_label_without_key() { }

#[tokio::test]
async fn single_slot_endpoint_serializes_requests() { }
```

Isi tiap test:
- `streams_tool_call_from_first_model`: mock `POST /v1/chat/completions` membalas body SSE dua baris tool_call + `[DONE]` dengan header `content-type: text/event-stream`; assert `reply.tool_calls[0].name == "navigate"` dan `reply.used_native_tools`.
- `unauthorized_model_is_skipped_and_breaker_opens`: model A di mock server 1 membalas 401 `{"error":{"message":"Invalid API Key"}}`, model B di server 2 membalas sukses; assert balasan dari label B, lalu request kedua tidak lagi memanggil server 1 (`expect(1)` di mock A).
- `tools_unsupported_retries_same_model_without_tools`: request pertama dengan `tools` dibalas 400 `"tools not supported"`, request tanpa `tools` sukses; assert sukses dan `!used_native_tools`.
- `failed_stream_falls_back_to_non_stream_on_same_model`: request `stream:true` dibalas 500, request `stream:false` dibalas JSON `choices[0].message.content = "hi"`; assert `content == "hi"` dan chunk `Content("hi")` dipancarkan.
- `bad_request_stops_failover_immediately`: model A 422, model B tidak boleh dipanggil (`expect(0)`); error diawali label A.
- `unreachable_endpoint_reports_label_without_key`: base URL `http://127.0.0.1:9/v1`, key `"kb-secret"`; error diawali `"All models failed — "`, mengandung label, tidak mengandung `"kb-secret"`, selesai di bawah 5 detik.
- `single_slot_endpoint_serializes_requests`: mock dengan delay 300 ms, dua `chat` bersamaan ke endpoint yang sama; total waktu minimal 600 ms.

- [x] **Step 2: Jalankan**, expected FAIL.
- [x] **Step 3: Implementasi** alur failover persis `ai.rs:470-611`: route → attempt order → per model: coba stream dengan tools bila didukung; `ToolsUnsupported` → tandai lalu coba tanpa tools; bila stream gagal → coba non-stream di model yang sama; sukses → `record_success`; gagal → `record_failure`, `BadRequest` langsung return `"{label}: {err}"`, lainnya dikumpulkan; akhir `"All models failed — a | b"`. Header `Authorization: Bearer` hanya bila key tidak kosong. Error transport reqwest dipetakan ke `classify_error(0, ...)` dengan pesan yang tidak memuat header. Status non-2xx dibaca body-nya lalu `classify_error(status, body)`. Slot di-`acquire` sebelum setiap percobaan dan dilepas setelahnya.
- [x] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [x] **Step 5: Commit** `feat(llm): add http transport, endpoint slots, and failover client`

---

### Task 7: Probe kapabilitas dan uji live ke Qwen kroombox

**Files:**
- Create: `llm/capabilities.rs`
- Test: `tests/llm_capabilities.rs`, `tests/live_qwen.rs`

**Interfaces:**
- Consumes: `LlmClient`, `ModelSpec`
- Produces:
  - `pub struct EndpointCapabilities { pub model_ids: Vec<String>, pub context_tokens: Option<u32>, pub vision: bool, pub total_slots: Option<usize> }`
  - `pub async fn probe_capabilities(http: &reqwest::Client, base_url: &str, api_key: &str) -> Result<EndpointCapabilities, String>`
  - `pub fn apply_capabilities(spec: &mut ModelSpec, caps: &EndpointCapabilities)` mengisi `context_tokens` dan `vision` bila masih default.

- [ ] **Step 1: Tulis test yang gagal**

`tests/llm_capabilities.rs` memakai `wiremock` dengan fixture yang meniru respons kroombox:
- `GET /v1/models` → `data[0].id = "/mnt/hdd/nmd/models/qwen4/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf"`, `data[0].meta.n_ctx = 262144`, `data[0].architecture.input_modalities = ["text"]`
- `GET /props` → `{"total_slots":1,"modalities":{"vision":false}}`

Assert `context_tokens == Some(262_144)`, `!vision`, `total_slots == Some(1)`. Test kedua: `/props` 404 tetap sukses dengan `total_slots == None`.

`tests/live_qwen.rs` diberi `#[ignore]`, membaca `AGENTIC_BASE_URL` dan `AGENTIC_API_KEY` dari env, menjalankan probe lalu `chat_stream` dengan satu tool `navigate` dan pesan `"Open https://example.com"`; assert ada tool call `navigate` dengan argumen `url` berisi `example.com`.

- [ ] **Step 2: Jalankan `cargo test -p agentic-core --test llm_capabilities`**, expected FAIL.
- [ ] **Step 3: Implementasi** `/props` berada di root server: buang sufiks `/v1` dari base URL. Probe tidak pernah gagal hanya karena `/props` tidak ada.
- [ ] **Step 4: Jalankan unit test**, expected PASS. **Jalankan uji live (user menyediakan key lewat env, tidak di-commit):**

```bash
AGENTIC_BASE_URL=http://100.90.80.90:8090/v1 AGENTIC_API_KEY=<key> cargo test -p agentic-core --test live_qwen -- --ignored --nocapture
```

Expected: PASS.

- [ ] **Step 5: `scripts/check.sh`, lalu commit** `feat(llm): probe endpoint capabilities and add live qwen test`

---

### Task 8: `extract_json`, pemetaan tool call ke aksi, label read-only

**Files:**
- Create: `crates/agentic-core/src/agent/mod.rs`, `agent/extract_json.rs`, `crates/agentic-core/src/tools/mod.rs`, `tools/action_mapping.rs`, `tools/browser_aliases.rs`, `tools/read_only.rs`
- Test: `tests/agent_parsing.rs`

**Interfaces:**
- Produces:
  - `pub fn extract_json(text: &str) -> Option<Value>`
  - `pub fn tool_call_to_action(name: &str, arguments: &Value) -> Value`
  - `pub fn is_read_only(name: &str) -> bool`

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn extract_json_from_fenced_reply() {
    assert_eq!(extract_json("Sure:\n```json\n{\"action\":\"done\",\"summary\":\"ok\"}\n```").unwrap()["action"], "done");
    assert!(extract_json("no json here").is_none());
}

#[test]
fn extract_json_skips_stray_braces() {
    let v = extract_json("note: {unbalanced} then {\"action\":\"done\",\"summary\":\"ok {with brace}\"} trailing }").unwrap();
    assert_eq!(v["summary"], "ok {with brace}");
}

#[test]
fn plain_tool_becomes_action_with_args() {
    assert_eq!(tool_call_to_action("click", &json!({"ref":"e3"})), json!({"action":"click","ref":"e3"}));
}

#[test]
fn browser_interact_scroll_up_maps_to_negative_dy() {
    let action = tool_call_to_action("browser_interact", &json!({"action":"scroll","value":"up","selector_or_id":"#feed"}));
    assert_eq!(action, json!({"action":"scroll","dy":-700,"selector":"#feed"}));
}

#[test]
fn browser_wait_networkidle_caps_at_3000ms() {
    let action = tool_call_to_action("browser_wait", &json!({"condition":"networkidle","timeout_ms":9000}));
    assert_eq!(action["action"], "wait_for");
    assert_eq!(action["ms"], 3000);
}

#[test]
fn organize_files_moves_action_to_op() {
    let action = tool_call_to_action("organize_files", &json!({"action":"move"}));
    assert_eq!((action["action"].as_str(), action["op"].as_str()), (Some("organize_files"), Some("move")));
}

#[test]
fn schedule_and_delegate_are_not_read_only() {
    assert!(is_read_only("list_tabs"));
    assert!(!is_read_only("schedule"));
    assert!(!is_read_only("delegate_task"));
    assert!(!is_read_only("click"));
}
```

- [ ] **Step 2: Jalankan**, expected FAIL.
- [ ] **Step 3: Implementasi** `extract_json` persis `ai.rs:1116-1155`. `tool_call_to_action` persis `agent_tools.rs:68-170`: alias `browser_*` dipisah ke `browser_aliases.rs` agar tiap file di bawah 200 baris; konstanta `SCROLL_STEP_PX = 700`, `DEFAULT_WAIT_MS = 10_000`, `NETWORK_IDLE_CAP_MS = 3_000`. `is_read_only` memakai daftar `agent_tools.rs:19-58` dikurangi `schedule` dan `delegate_task` (celah 8 di spec).
- [ ] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [ ] **Step 5: Commit** `feat(agent): parse json replies and map tool calls to actions`

---

### Task 9: State agent, port, dan observasi

**Files:**
- Create: `agent/state.rs`, `agent/reply_slot.rs`, `agent/ports.rs`, `agent/observation.rs`, `agent/completion.rs`
- Test: `tests/agent_state.rs`

**Interfaces:**
- Consumes: `ChatReply`, `ToolCall`
- Produces:
  - `pub type ReplySlot = Arc<Mutex<Option<Result<ChatReply, String>>>>`
  - `pub struct AgentState { pub running: bool, pub paused: bool, pub messages: Vec<Value>, pub tool_queue: VecDeque<ToolCall>, pub active_tool_call_id: Option<String>, pub pending_at: Option<Instant>, pub stall: u32, pub step: u32, pub max_steps: u32, pub json_retries: u32, pub model_retries: u32, pub llm_in_flight: bool, pub awaiting_completion: bool, pub bad_models: Vec<String>, pub preferred_model: Option<String>, pub run_input_tokens: u64, pub run_output_tokens: u64, pub question: Option<String>, pub reply: ReplySlot }` dengan `Default`
  - `pub fn push_observation(state: &mut AgentState, text: impl Into<String>)`
  - `pub enum CompletionEvent { Observation { text: String } }`
  - `pub enum ActionOutcome { Continue { observation: String }, Async, Done { summary: String }, AskUser { question: String }, Stop { reason: String } }`
  - `pub trait ActionExecutor { fn execute(&mut self, action: &Value) -> ActionOutcome; }`
  - `pub trait LlmPort { fn start(&self, messages: Vec<Value>, sink: ReplySlot); }`
  - `pub trait AgentUi { fn log(&self, line: &str); fn status(&self, text: &str); }`
  - Konstanta `DEFAULT_MAX_STEPS: u32 = 40`

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn observation_goes_to_active_tool_call() {
    let mut state = AgentState::default();
    state.active_tool_call_id = Some("call_0".into());
    push_observation(&mut state, "clicked");
    assert_eq!(state.messages.last().unwrap(), &json!({"role":"tool","tool_call_id":"call_0","content":"clicked"}));
    assert!(state.active_tool_call_id.is_none());
}

#[test]
fn observation_without_tool_call_is_user_message() {
    let mut state = AgentState::default();
    push_observation(&mut state, "page loaded");
    assert_eq!(state.messages.last().unwrap()["role"], "user");
}

#[test]
fn default_soft_step_limit_is_40() {
    assert_eq!(AgentState::default().max_steps, DEFAULT_MAX_STEPS);
}
```

- [ ] **Step 2: Jalankan**, expected FAIL.
- [ ] **Step 3: Implementasi** sesuai `agent.rs:5435-5449` untuk `push_observation`. Field lain dari struct `Agent` Mochi (`agent.rs:905`) yang tidak dipakai rencana ini ditambahkan oleh rencana yang membutuhkannya, bukan sekarang.
- [ ] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [ ] **Step 5: Commit** `feat(agent): add agent state, ports, and observation routing`

---

### Task 10: Penanganan balasan model

**Files:**
- Create: `agent/reply_handler.rs`, `agent/text_reply.rs`, `agent/model_error.rs`
- Test: `tests/agent_reply.rs`

**Interfaces:**
- Consumes: Task 8, Task 9
- Produces:
  - `pub fn apply_reply(state: &mut AgentState, reply: Result<ChatReply, String>, now: Instant, ui: &dyn AgentUi) -> ReplyEffect`
  - `pub enum ReplyEffect { DispatchQueue, ExecuteAction(Value), Scheduled, Stopped }`
  - Konstanta `MAX_JSON_RETRIES: u32 = 2`, `MAX_MODEL_RETRIES: u32 = 3`, `NOT_JSON_NUDGE = "Your last reply was not valid JSON. Send ONLY one JSON object."`

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn tool_calls_become_assistant_message_and_queue() {
    let mut state = AgentState::default();
    let effect = apply_reply(&mut state, Ok(reply_with_calls(&["click", "ask_user"])), Instant::now(), &NullUi);
    assert_eq!(effect, ReplyEffect::DispatchQueue);
    let msg = state.messages.last().unwrap();
    assert_eq!(msg["role"], "assistant");
    assert_eq!(msg["content"], Value::Null);
    assert_eq!(msg["tool_calls"][0]["function"]["arguments"], "{}");
    assert_eq!(state.tool_queue.front().unwrap().name, "ask_user");
}

#[test]
fn json_text_reply_executes_action() {
    let mut state = AgentState::default();
    let effect = apply_reply(&mut state, Ok(text_reply("{\"action\":\"done\",\"summary\":\"ok\"}")), Instant::now(), &NullUi);
    assert_eq!(effect, ReplyEffect::ExecuteAction(json!({"action":"done","summary":"ok"})));
}

#[test]
fn prose_three_times_stops_the_run() {
    let mut state = AgentState { running: true, ..Default::default() };
    let now = Instant::now();
    assert_eq!(apply_reply(&mut state, Ok(text_reply("hello")), now, &NullUi), ReplyEffect::Scheduled);
    assert_eq!(state.messages.last().unwrap()["content"], NOT_JSON_NUDGE);
    assert_eq!(apply_reply(&mut state, Ok(text_reply("hello")), now, &NullUi), ReplyEffect::Scheduled);
    assert_eq!(apply_reply(&mut state, Ok(text_reply("hello")), now, &NullUi), ReplyEffect::Stopped);
    assert!(!state.running);
}

#[test]
fn model_error_backs_off_2_4_8_then_pauses() {
    let mut state = AgentState { running: true, ..Default::default() };
    let now = Instant::now();
    for secs in [2, 4, 8] {
        assert_eq!(apply_reply(&mut state, Err("All models failed — Qwen: connection refused".into()), now, &NullUi), ReplyEffect::Scheduled);
        assert_eq!(state.pending_at, Some(now + Duration::from_secs(secs)));
    }
    assert_eq!(apply_reply(&mut state, Err("All models failed — Qwen: connection refused".into()), now, &NullUi), ReplyEffect::Stopped);
    assert!(state.paused && !state.running);
}

#[test]
fn unauthorized_error_records_bad_model_label() {
    let mut state = AgentState { running: true, ..Default::default() };
    apply_reply(&mut state, Err("All models failed — Qwen: 401 Invalid API Key".into()), Instant::now(), &NullUi);
    assert_eq!(state.bad_models, ["Qwen"]);
}
```

Helper `reply_with_calls`, `text_reply`, `NullUi` di file test. `ReplyEffect` butuh `PartialEq`, `Debug`. Label model untuk `bad_models` diambil dari segmen `"<label>: "` setelah `"All models failed — "` (rencana ini belum punya daftar model settings; rencana 04 menggantinya dengan pencocokan ke settings seperti Mochi).

- [ ] **Step 2: Jalankan**, expected FAIL.
- [ ] **Step 3: Implementasi** mengikuti `agent.rs:4751-4880` dan `agent.rs:5451-5473`, dengan dua titik yang diserahkan ke rencana 04 lewat cabang yang sudah ada sekarang: error konteks (`is_context_or_limit_error`) untuk sementara diperlakukan seperti error model biasa; kompresi riwayat dan handoff dipasang di rencana 04. Token run dijumlahkan; `preferred_model` diisi label model; `llm_in_flight` di-set `false` setiap kali balasan diterapkan.
- [ ] **Step 4: Jalankan test dan `scripts/check.sh`**, expected PASS.
- [ ] **Step 5: Commit** `feat(agent): apply model replies, json nudges, and model error backoff`

---

### Task 11: Tick, dispatch, advance, dan loop ujung ke ujung

**Files:**
- Create: `agent/runtime.rs`, `agent/tick.rs`, `agent/dispatch.rs`, `agent/advance.rs`, `agent/llm_bridge.rs`
- Test: `tests/agent_loop.rs`, `tests/support/mod.rs`

**Interfaces:**
- Consumes: semua sebelumnya
- Produces:
  - `pub struct AgentRuntime<E: ActionExecutor, L: LlmPort, U: AgentUi> { pub state: AgentState, executor: E, llm: L, ui: U, completions: std::sync::mpsc::Receiver<CompletionEvent> }`
  - `impl AgentRuntime { pub fn new(executor: E, llm: L, ui: U, completions: Receiver<CompletionEvent>) -> Self; pub fn start(&mut self, system_prompt: &str, task: &str, now: Instant); pub fn tick(&mut self, now: Instant); }`
  - `pub struct LlmBridge { client: Arc<LlmClient>, runtime: tokio::runtime::Handle, request_template: ChatRequest, stream_sink: Arc<Mutex<String>> }` yang mengimplementasikan `LlmPort` dengan `tokio::spawn` ke `client.chat_stream`.
  - Konstanta `TICK_INTERVAL = Duration::from_millis(500)`, `STREAM_FLUSH_INTERVAL = Duration::from_millis(100)`, `STALL_TICK_LIMIT: u32 = 20`

- [ ] **Step 1: Tulis test yang gagal**

```rust
#[test]
fn scripted_run_plans_navigates_and_finishes() {
    let (mut rt, probe) = runtime_with_script(vec![
        reply_with_call("plan", json!({"milestones":["open page"]})),
        reply_with_call("navigate", json!({"url":"https://example.com"})),
        reply_with_call("done", json!({"summary":"opened"})),
    ]);
    let mut now = Instant::now();
    rt.start("SYSTEM", "open example.com", now);
    for _ in 0..20 { now += TICK_INTERVAL; rt.tick(now); }
    assert!(!rt.state.running);
    assert_eq!(probe.executed_actions(), ["plan", "navigate", "done"]);
    assert_eq!(tool_messages(&rt.state), 2);
}

#[test]
fn watchdog_does_not_fire_while_llm_in_flight() {
    let (mut rt, probe) = runtime_with_hanging_llm();
    let mut now = Instant::now();
    rt.start("SYSTEM", "task", now);
    for _ in 0..60 { now += TICK_INTERVAL; rt.tick(now); }
    assert_eq!(probe.llm_start_count(), 1);
}

#[test]
fn watchdog_rearms_after_20_idle_ticks() {
    let (mut rt, _probe) = runtime_with_script(vec![]);
    let mut now = Instant::now();
    rt.state.running = true;
    for _ in 0..21 { now += TICK_INTERVAL; rt.tick(now); }
    assert_eq!(rt.state.pending_at, Some(now));
}

#[test]
fn async_action_waits_for_completion_event() {
    let (mut rt, probe, sender) = runtime_with_async_action("web_search");
    let mut now = Instant::now();
    rt.start("SYSTEM", "search", now);
    for _ in 0..5 { now += TICK_INTERVAL; rt.tick(now); }
    assert_eq!(probe.llm_start_count(), 1);
    sender.send(CompletionEvent::Observation { text: "results".into() }).unwrap();
    for _ in 0..3 { now += TICK_INTERVAL; rt.tick(now); }
    assert_eq!(probe.llm_start_count(), 2);
}

#[test]
fn soft_step_limit_pauses_run() {
    let (mut rt, probe) = runtime_with_endless_clicks();
    rt.state.max_steps = 3;
    let mut now = Instant::now();
    rt.start("SYSTEM", "loop", now);
    for _ in 0..40 { now += TICK_INTERVAL; rt.tick(now); }
    assert!(rt.state.paused);
    assert_eq!(probe.llm_start_count(), 3);
}
```

`tests/support/mod.rs` berisi `Probe` (dibagi lewat `Arc`, dengan `executed_actions() -> Vec<String>` dan `llm_start_count() -> usize`), `ScriptedLlm` (mengisi `ReplySlot` langsung dari antrean balasan, menghitung panggilan `start`), `HangingLlm` (tidak pernah mengisi slot), `RecordingExecutor` (mencatat nama aksi; `done` → `ActionOutcome::Done`, nama di set async → `ActionOutcome::Async`, lainnya `Continue`), dan `NullUi` (juga dipakai `tests/agent_reply.rs` lewat `mod support;`). Untuk test async, aksi async tidak mendorong observasi; observasi datang dari `CompletionEvent`.

- [ ] **Step 2: Jalankan**, expected FAIL.
- [ ] **Step 3: Implementasi** urutan `tick` (padanan `agent.rs:4527-4905`, subset rencana ini):
  1. Kuras satu `CompletionEvent` bila ada → `push_observation`, `pending_at = now`, `return`.
  2. Bila ada aksi async yang menunggu (`awaiting_completion`), `stall = 0`, `return`.
  3. Bila `!running` → `return`.
  4. Ambil isi `ReplySlot`; bila ada → `apply_reply` lalu jalankan `ReplyEffect` (`DispatchQueue` → `dispatch_next`, `ExecuteAction` → eksekusi) → `return`.
  5. Bila `llm_in_flight` → `stall = 0`, `return` (perbaikan celah 11).
  6. Bila `pending_at` ada dan `now >= due` → `stall = 0`; antrean tidak kosong → `pending_at = None`, `dispatch_next`; kosong → `advance`. `return`.
  7. `stall += 1`; bila `stall > STALL_TICK_LIMIT` → `stall = 0`, log `"↻ retrying step"`, `pending_at = Some(now)`.

  `dispatch_next` padanan `agent.rs:5425-5433`: pop antrean → `tool_call_to_action` → set `active_tool_call_id` → eksekusi. Hasil `ActionOutcome`: `Continue` → `push_observation`, `pending_at = now`; `Async` → `awaiting_completion = true`; `Done` → `running = false`, status `"Done"`; `AskUser` → `question = Some`, `running = false`; `Stop` → `running = false`.

  `advance` padanan `agent.rs:5036-5110` subset: bila `max_steps > 0 && step >= max_steps` → `paused = true`, `running = false`, status `"Paused (step limit)"` (rencana 04 menambah handoff di sini); `step += 1`; status `"Step {step}/{max}"`; `llm_in_flight = true`; `llm.start(messages.clone(), reply.clone())`.

  `start`: reset state, `messages = [system, user(task)]`, `running = true`, `pending_at = Some(now)`.

  `LlmBridge::start`: spawn task tokio yang memanggil `chat_stream`, chunk `Content` dan `Reasoning` ditambahkan ke `stream_sink` (flush ke UI dikerjakan rencana 02 dengan interval `STREAM_FLUSH_INTERVAL`), hasil ditulis ke slot.
- [ ] **Step 4: Jalankan semua test dan `scripts/check.sh`**, expected PASS.
- [ ] **Step 5: Commit** `feat(agent): add tick state machine, dispatch, advance, and llm bridge`

---

## Self-review

- **Cakupan spec untuk rencana ini:** `llm::provider`, `llm::request`, `llm::stream`, `llm::errors`, `llm::breaker`, `llm::router`, `llm::slots` → Task 2–7. `agent::state`, `agent::tick`, `agent::advance` (subset), `agent::reply`, `agent::dispatch` → Task 9–11. Kapabilitas model (spec 12) → Task 7. Celah 8 → Task 8. Celah 11 → Task 11. Secret tidak bocor → Task 2, 6. Bagian lain spec ada di rencana 02–10.
- **Sengaja ditunda dengan titik sambung yang jelas:** kompresi riwayat dan handoff saat error konteks atau batas langkah (rencana 04), snapshot halaman di `advance` (rencana 02), prompt sistem dinamis (rencana 04), skema 91 tool dan test `every_tool_maps_to_a_legacy_action` (rencana 03), pencatatan token usage ke `token_stats` (rencana 04, celah 7), `chat_via_node` relay LAN Slancar (dievaluasi di rencana 04; bila bukan bagian agent, dicatat sebagai non-goal).
