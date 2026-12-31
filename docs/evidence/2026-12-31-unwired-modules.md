# Unwired modules audit (2026-12-31)

Method: for every top-level module and every file in `agent/` of `crates/agentic-core/src`, counted references outside the defining file and tests across `agentic-core`, `app/src`, `agentic-cli/src`, `agentic-linux`. Then listed every `pub fn/struct/enum/const/trait` whose name appears in no other production file, and checked each by hand. No source was edited.

Headline: the features named in the plan notes are all wired in the app. Real gaps are small, plus a large CLI-headless gap.

## Classification of the plan-note features

| Feature | Module | App | CLI headless | Hook point |
| --- | --- | --- | --- | --- |
| Smart approval | `agent/smart_consent.rs` | WIRED (`app/src/agent_host/smart_setup.rs`, `models.rs:165`) | NOT WIRED | see gap C1 |
| Cached search | `net/cached_research.rs`, `search_cache.rs`, `web_caches.rs` | WIRED (`agent_host/actions/web.rs`) | NOT WIRED | see gap C2 |
| Side questions | `agent/side_question.rs` | WIRED (`agent_host/side_questions.rs`) | not applicable (interactive) | none |
| Skill curator | `curator/`, `agent/curator_hook.rs` | WIRED (`automation_setup.rs`, `with_curator`) | NOT WIRED | leave |
| Key rotation | `llm/key_pool*.rs`, `key_rotation.rs` | WIRED via `failover.rs` lease/settle | WIRED (`KeyPoolSet` in cli) | none |
| Saving mode | `llm/saving/`, `agent/saving_route.rs` | WIRED (`set_saving_policy`) | WIRED | none |
| Mixture | `llm/mixture/`, `agent/mixture_*.rs` | WIRED (`models.rs:109 set_mixture_config`) | NOT WIRED | see gap C3 |
| Replay | `replay/`, `agent/replay_recorder.rs` | WIRED (`replay_setup.rs`, `ops_replay.rs` undo and resume) | NOT WIRED | leave |

Other modules with zero production callers outside themselves: none at module level. Every top-level directory in `agentic-core/src` is referenced from the app or from another wired module. `context_refs` and `update` are referenced only from the app (`refs_flow.rs`, `ops_update.rs`).

Modules wired in BOTH app and CLI: `llm` core and key pools, saving policy, memory, skills, files, approvals, code runner, context compress, continuation, run store.
Modules wired in CLI ONLY: none.

## NOT WIRED items, ranked by user-visible value

### 1. Plan mode toggle
- Path: `crates/agentic-core/src/agent/plan_mode.rs` (`set_plan_mode`, `plan_mode_allows`, `PLAN_MODE_NOTE`).
- Does: read-only planning turn. Dispatch refuses mutating tools (`dispatch.rs:102 plan_mode_refuses`) and the system prompt appends the note (`system_prompt.rs:61`).
- State: engine is complete, but nothing in `app/` or `agentic-cli/` ever calls `set_plan_mode`, so the flag stays `false`.
- Hook: app op in `app/src/agent_host/ops_run.rs` or `session.rs` (new `set_plan_mode` op calling `runtime.set_plan_mode`) plus a composer toggle in `app/ui/js/composer.js`; CLI flag `--plan` in `crates/agentic-cli/src/args.rs` applied in `headless_runner.rs`.
- Effort: S.
- Recommendation: wire.

### 2. Background delegates
- Path: `crates/agentic-core/src/delegate/background.rs` (`BackgroundDelegates`, `start`, `take_for_new_turn`, `turn_message`, `HANDLE_PREFIX`, `BACKGROUND_LIMIT_ERROR`).
- Does: run a sub-agent in the background, hand back a handle, and inject the result into the next turn.
- State: exported from `delegate/mod.rs` but no code outside the module constructs it. `builtin_delegate.rs` and `with_delegate` do not reference it.
- Hook: construct in the delegate setup used by `with_delegate` (`app/src/agent_host/` delegate setup), start from `agent/builtin_delegate.rs` when the call sets background, drain with `take_for_new_turn` at the start of a turn in `agent/tick.rs` or `run_steps.rs`.
- Effort: M.
- Recommendation: wire (parallel research is a visible win) or delete if foreground delegate is enough.

### 3. Self-update apply
- Path: `crates/agentic-core/src/update/mod.rs` (`Updater`, `apply_update`).
- Does: installs a newer release after `check_for_update`.
- State: `app/src/agent_host/ops_update.rs` only checks; no `Updater` implementation exists anywhere.
- Hook: implement `Updater` in `app/src/agent_host/ops_update.rs`, call `apply_update` from a new `update_apply` op, button in `app/ui/js/pages_settings.js`.
- Effort: M (needs a Tauri updater or package-specific installer, signing).
- Recommendation: leave as library until packaging story exists.

### 4. Parental PIN change and extra time
- Path: `crates/agentic-core/src/parental/profile.rs` (`change_pin`, `verify_for_session`), `parental/quota.rs` (`grant_extra_time`).
- Does: parent changes PIN, unlocks a parent session, grants a child more minutes. Covered only by `crates/agentic-core/tests/parental_approval_quota.rs`.
- Hook: `app/src/agent_host/ops_parental.rs` (new ops) with UI in `app/src/tabs/parental.rs`.
- Effort: S each.
- Recommendation: wire `grant_extra_time` and `change_pin` (users hit the quota message with no remedy); check whether `verify_for_session` is superseded before keeping.

### 5. Manual curator controls
- Path: `crates/agentic-core/src/curator/run.rs` (`run_now`, `set_paused`, `maybe_run`, `idle_secs`).
- Does: run the skill curator on demand and pause it.
- State: only the automatic idle tick (`curator_hook.rs` calling `Curator::tick`) is wired.
- Hook: ops in `app/src/agent_host/ops_pages_settings.rs` calling the curator held by `automation_setup.rs`.
- Effort: S.
- Recommendation: wire `run_now` and `set_paused`; `maybe_run` can become private.

### 6. Key pool header feedback
- Path: `crates/agentic-core/src/llm/key_pool.rs` (`observe_headers`), `llm/rate_limit.rs` (`is_exhausted` only used inside), `llm/endpoint_slots.rs` (`set_capacity`).
- Does: feeds provider rate-limit headers into key selection, and sets per-endpoint concurrency.
- Hook: `llm/key_rotation.rs settle_key` (pass response headers) and the app model settings that build `EndpointSlots`.
- Effort: S to M.
- Recommendation: wire `observe_headers`; delete or wire `set_capacity`.

### 7. Duplicate API `with_rotation`
- Path: `crates/agentic-core/src/llm/key_rotation.rs`.
- State: unused; `failover.rs` uses `lease_key` and `settle_key` instead.
- Effort: S.
- Recommendation: delete.

### 8. MCP health sweep, skill URL install, misc helpers
- `mcp/health.rs check_all`: unused; app uses `status_summary` only. Hook: `app/src/agent_host/ops_mcp.rs` refresh op. Effort S. Wire.
- `skills/install.rs install_from_url`: only reached through the `install` dispatcher inside the same file. Confirm the dispatcher is called from `ops_pages_*`; if not, wire in the skills page. Effort S.
- `vector/mod.rs OptimizedSvg` constants, `ui_text/translate.rs tr_in tr_render_in catalog_keys`, `models_registry/http.rs models_dev`, `settings/orchestration.rs orchestrator_models`, `llm/saving/tracker.rs diverted_tasks`, `llm/saving/kind.rs is_light`, `memory/visit_history.rs record_at`, `marks/store.rs latest_id`, `tool_registry/registry.rs names_from`, `tabs/registry.rs from_session`, `mcp/stdio.rs pid`, `llm/think_scrubber.rs is_holding`, `llm/model_spec.rs parse_line`: no production caller. Recommendation: delete each unless a test needs it (then make it `pub(crate)` under `cfg(test)` is not allowed by the no-dead-code rule, so delete the test too).
- Effort: S in total.

## CLI headless gaps (wired in app, absent in `agentic-cli`)

`with_*` builders called from `app/src/agent_host` but never from `crates/agentic-cli/src`: smart approval, replay, curator, harness, shell hooks, parental, goals, scheduler, watch, mcp and mcp config, delegate, cli agents, documents, external, fibo, estop, injection alert, savings tracker, site notes, transcriber, hot bookmarks, job executor, script runner, shadow, write gate, memory embedder, default skills, clock; plus `set_mixture_config`, `set_preferred_models`, `cached_search_results`, `cached_web_extract`, `cached_web_search_report`.

- C1 Smart approval in headless: hook `crates/agentic-cli/src/headless_runner.rs` next to `with_approvals`, mirroring `app/src/agent_host/smart_setup.rs`. Effort S. Value: fewer stalls in unattended runs. Wire.
- C2 Cached web search in headless: hook `crates/agentic-cli/src/headless_executor.rs` web_search and web_extract arms, mirroring `agent_host/actions/web.rs` with `WebCaches`. Effort S. Value: eval runs hit timeouts on `web_research` tasks (see `docs/evidence/eval-baseline-2026-12-31.md`, 3 of 4 FAIL by timeout at 150 s), caching and fewer repeated fetches help. Wire.
- C3 Mixture in headless: `headless_runner.rs` after `set_saving_policy` call `bridge.set_mixture_config(settings.agent_mixture.clone())`. Effort S. Wire only if eval should cover mixture.
- Others (curator, parental, goals, scheduler, hot bookmarks, replay recorder, shell hooks, harness): leave as app-only; they depend on a UI or a long-lived process.

## Summary of recommendations

| Item | Effort | Action |
| --- | --- | --- |
| Plan mode toggle | S | wire |
| CLI cached search | S | wire |
| CLI smart approval | S | wire |
| Parental PIN change and extra time | S | wire |
| Curator run_now and pause | S | wire |
| Background delegates | M | wire or delete |
| Key header feedback | S | wire |
| Self-update apply | M | leave as library |
| `with_rotation` and dead helpers | S | delete |

Caveat: the pub-item scan is name based. A name that is reused elsewhere would hide a dead item, and trait-dispatched or macro-generated calls could produce false positives. Items in section 8 should be confirmed with `cargo build` after deletion.
