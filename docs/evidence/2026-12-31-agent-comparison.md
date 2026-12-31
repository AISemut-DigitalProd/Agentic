# Agent comparison: Agentic vs Hermes Agent vs opencode vs Command Code

Date: 2026-12-31

## Scope and evidence rules

- Agentic: this repository, branch `agent-tidy`, paths relative to `crates/agentic-core/` unless noted.
- Hermes: local checkout at `~/.hermes/hermes-agent`, paths relative to it.
- opencode: GitHub `anomalyco/opencode`, branch `dev`, paths relative to `packages/core/src/`. The older layout `packages/opencode/src/session/prompt/*.txt` no longer exists on `dev`.
- Command Code: closed source. Its system prompt is not public. Evidence is the vendor docs at `commandcode.ai/docs/*`. Pages under `/docs/harness-engineering/*` are vendor marketing and every claim from them is marked "vendor claim".
- "Not found" means a targeted search returned nothing, not proof of absence.
- Not verified: the isolation mechanism behind Agentic's `CodeSandbox` trait (`code/job.rs`), Agentic prompt-cache marking beyond Claude models (`llm/cache_marks.rs` gates on `wants_cache_marks`), Hermes subagent and MCP internals beyond file names.

## 1. Matrix

### 1.1 System prompt structure and behavior rules

| Agent | Summary |
|---|---|
| Agentic | One long `assets/prompts/system.md` (68 lines): language rule, how you work, finishing the job, parallel calls, thinking, talking to the user, tool use, safety, do and don't, skills, long tasks. Stable prompt plus a separate runtime note (`src/prompt/dynamic.rs`). One prompt for every model. |
| Hermes | Composed in `agent/prompt_builder.py`: identity behavior spec with sizing rule and named prohibitions, plus guidance blocks (task completion, parallel calls, memory, session search, skills, steer, platform hints, Google-model operational guidance, kanban). Follow-through block gated per model family (`agent/model_guidance/follow_through.py`). |
| opencode | Minimal base prompt `session/runner/prompt/system.txt` (15 lines) plus per-model prompts in `plugin/system-prompt/` (`gpt.txt`, `anthropic.txt`, `kimi.txt`, `meta*.txt`). Per-tool guidance injected only when the tool exists (`session/system-prompt.ts`). |
| Command Code | Not public. Docs show AGENTS.md memory in three tiers, `/init`, taste profile (`taste-1`) learned per user. |

### 1.2 Reasoning and chain-of-thought handling

| Agent | Summary |
|---|---|
| Agentic | Prompt says think privately. `llm/think_scrubber.rs` strips think, thinking, reasoning, thought, reasoning_scratchpad tags. Effort via model tags (`llm/effort_ladder.rs`, `llm/reasoning.rs`). |
| Hermes | Stateful streaming scrubber `agent/think_scrubber.py`. `/reasoning` and `/fast` commands. Failover reasons for thinking-signature and reasoning-mandatory errors (`agent/error_classifier.py`). |
| opencode | Text verbosity set low for OpenAI models (`plugin/verbosity.ts`). Reasoning handled per provider; no dedicated scrubber found in the files read. |
| Command Code | `/effort` command; separate model per plan phase (docs `plan-mode`). |

### 1.3 Response style

| Agent | Summary |
|---|---|
| Agentic | Direct, scale length to the ask, no filler labels, no narrating tool calls, inline `[site](url)` citations, no Sources list, reply in user language. |
| Hermes | Sizing rule, named prohibitions, earned-depth clause; platform hints (desktop reply hint). |
| opencode | Concise, clear file paths, lead final answer with outcome, intermediate commentary only if informative (`plugin/system-prompt/gpt.txt`). |
| Command Code | Not public. |

### 1.4 Tool set and tool-call protocol

| Agent | Summary |
|---|---|
| Agentic | 91 tools (`tool_registry`, `TOOL_COUNT=91`), core set plus `tool_search`, `batch` of 2 to 10 steps, text-mode fallback for non-native models (`llm/text_mode.rs`). Malformed JSON args get a resend message (`agent/malformed_call.rs`); schema check in `tool_registry/validate.rs` rejects, does not repair. |
| Hermes | Large registry, `tools/tool_search.py`, argument coercion and validation (`tools/arg_coercion.py`, `tools/arg_validation.py`), clean truncation, process registry for background work. |
| opencode | File tools (edit, write, patch, read, glob, grep), shell, websearch, question, todo, skill, subagent, handoff, session-search, mcp-resource, codemode (`tool/plugin/*`). Schema-driven repair of bad args plus tool-name aliases (`plugin/tool-input-repair.ts`). |
| Command Code | read_file, edit_file, write_file, glob, grep, shell_command with shell_output and kill_shell, todo_write, web_search, web_fetch, agent, activate_skill, ask_user_question, plan_review, Codemode (docs `reference/tools`). Validate-then-repair of tool input (vendor claim). |

### 1.5 Permission and approval model

| Agent | Summary |
|---|---|
| Agentic | Risk levels Read, Write, External (`approval/risk.rs`), grants allow once, allow all, allow tools plus audit log (`approval/gate.rs`, `audit.rs`), smart approval with an LLM judge (`smart.rs`, `model_judge.rs`), outbound-data consent (`outbound_data.rs`), per-host and account consent, write approval, e-stop. |
| Hermes | `approval/` gate, floors, smart, yolo, preapproved, allowlist file, provenance. Hardline floors and user `approvals.deny` globs run before yolo (`approval/floors.py`). Deobfuscation variants in `approval/detection/`. |
| opencode | Wildcard rules over actions (read, edit, external_directory) per resource, saved rules (`permission/policy.ts`, `permission/saved.ts`). |
| Command Code | Modes default, accept-edits, plan, yolo, dont-ask. `allow`/`ask`/`deny` lists in `.commandcode/settings.json`; deny beats ask beats allow in every mode, enforced by the harness. Yolo is not switchable by slash command so the model cannot disable prompts. Project trust prompt. PreToolUse hooks. |

### 1.6 Security (injection, redaction, sandbox, egress)

| Agent | Summary |
|---|---|
| Agentic | Phrase-based injection signals (`safety/injection.rs`), untrusted fencing with tag-spoof neutralization (`safety/fence.rs`), 22 secret-prefix regexes plus private-key mask and head/tail masking (`safety/redact.rs`), egress policy: public IPs, standard ports, 5 redirects, 2 MiB, 15 s (`net/policy.rs`), OSV guard for MCP packages, parental controls, e-stop. |
| Hermes | Context-file injection scan (`_scan_context_content` in `agent/prompt_builder.py`), very broad redaction (`agent/redact.py` and many `redact_*.py`), `tools/url_safety.py`, `tools/path_security.py`, `tools/skills_guard.py`, `plugin_guard.py`, `read_deny_index.py`. |
| opencode | Goal objective wrapped in `<untrusted_objective>` (`plugin/goal/*.txt`), `<background-result>` declared not-the-user in the base prompt, external_directory permission. No redaction module found. |
| Command Code | Project trust gate (folder `.env`, `.mcp.json`, hooks not loaded until trusted), root/home delete breaker, workspace boundary, untrusted fencing on process output (vendor claim), headless mode blocks writes by default. |

### 1.7 Loop and stall guards

| Agent | Summary |
|---|---|
| Agentic | `guard/tool_loop/thresholds.rs` (exact failure warn 2, block 5; same-tool warn 3, halt 8; no-progress warn 2, block 5), screen stagnation after 3 actions, output repetition trim (`guard/repetition.rs`), denial repeat limit 3, follow-through gate (`guard/promise.rs`), verify and unrecovered gates, step budget 90. |
| Hermes | `agent/tool_guardrails.py`: identical-call notice at 3, A,B,A,B cycle detection, duplicate payload turned into a stub (min 512 chars), repeatable-tool whitelist. `agent/repetition_guard.py`, `agent/empty_response_guard.py`. |
| opencode | No doom-loop guard found in `session/*.ts`. Subagent depth limit (`session/subagent-depth.ts`). |
| Command Code | Stop hook can force revision (max 3 retries); max-turns exit code 8. |

### 1.8 Context management

| Agent | Summary |
|---|---|
| Agentic | Spillover of large tool output to run dir (16,000 char threshold, 4,000 preview, 48,000 turn budget, `context/spillover.rs`); history budget 100,000 chars, compress above 60 messages, 10-message tail, one-shot LLM summary (`context/hygiene/`); image eviction; stable prompt plus runtime note; cache marks for Claude (`llm/cache_marks.rs`). |
| Hermes | `agent/context_compressor.py`: cheap auxiliary model, protected head and tail, iterative summaries, token-budget tail, prune tool output first; `agent/compaction/` anchors, stubs, pin; `/compress`, `/context`; prompt-cache boundary (`agent/prompt_cache_boundary.py`). |
| opencode | `session/compaction.ts`: structured summary template, update-versus-fresh prompts, background summary started before the threshold, verbatim recent tail. `tool-output.ts`: 2000 lines or 50 KiB, saved 7 days. |
| Command Code | `/context` breakdown; tiered compaction at 50%, 80%, 90% with handoff brief, skills and images kept verbatim, fallback compaction model; `/compact`, `/autocompact` (docs `context`). |

### 1.9 Memory and skills

| Agent | Summary |
|---|---|
| Agentic | `memory/` (episodes, embeddings, transcript index, frozen block per run), `remember` and `note`, background review every 10 turns proposing memory and skills (`agent/background_review.rs`), `skills/` (learn, evolve, export scrub, fence), `curator/`, `search_skills`, `use_skill`, `create_skill`. |
| Hermes | `agent/curator.py`, `memory_manager.py`, `memory_tool.py`, `skill_manager_tool.py`, skills hub, skill linter and guard, `learn_prompt.py`, `background_review.py`, session search. |
| opencode | `skill/` discovery, skill tool, `plugin/home-memory.ts`, session search. |
| Command Code | Skills per agentskills.io standard, AGENTS.md memory tiers, taste learning with push and pull. |

### 1.10 Sub-agents and delegation

| Agent | Summary |
|---|---|
| Agentic | `delegate/` (background, worktree, budget, contract, runner), `agent/builtin_delegate.rs`, `ask_cli_agent` to local coding agents (`cli_agents/`). |
| Hermes | `tools/delegate_task_tool.py`, `agent/subagents/` (background, batch, worktree, receipts, resumable, effect fence, auto-resume), `agent/moa_loop.py`. |
| opencode | Subagent tool with depth limit; prompt says do not spawn subagents unless asked (`plugin/system-prompt/gpt.txt`). |
| Command Code | Built-in General, Explore (read-only), Plan agents; custom agents as Markdown in `.commandcode/agents/`. |

### 1.11 Model failover and rate-limit handling

| Agent | Summary |
|---|---|
| Agentic | `llm/failover.rs` ("All models failed"), breaker with cooldowns (`llm/breaker.rs`: permanent 300 s, transient 120 s after 3 failures), key pool and rotation, rate-limit headers (`llm/rate_limit.rs`), 3 retries with jittered backoff (`agent/model_error/`), 5 error kinds only (`llm/error_kind.rs`). |
| Hermes | About 35 failover reasons with recovery hints (`agent/error_classifier.py`), `rate_limit_tracker.py`, `fallback_cooldown.py`, credential pool, outage budget, cost-aware empty retry. |
| opencode | `model-retry.ts`: backoff 2 s to 10 s, 10 retries, honors retry-after up to 15 min, separate 1 hour unreachable-network window, certificate failures not retried. |
| Command Code | BYOK providers; headless exit codes 5 rate limited, 6 connection, 7 5xx, 10 insufficient credits. |

### 1.12 Error message UX

| Agent | Summary |
|---|---|
| Agentic | Short quota message without provider links, bilingual strings in `ui_text/`, pause status for paused model, "All models failed" joined list with log hint. |
| Hermes | `agent/turn_failure_copy.py`, `error_surface.py`, `api_error_summary.py` dedicated copy per failure class. |
| opencode | Not examined beyond retry code. Not verified. |
| Command Code | Numbered exit codes 0, 1, 3 to 11, 130 for headless mode. |

### 1.13 Slash commands

| Agent | Summary |
|---|---|
| Agentic | About 12 UI shortcuts in `app/ui/js/slash.js`: new, stop, retry, model, models, settings, skills, memory, history, usage, copy, help. |
| Hermes | 60+ in `hermes_cli/commands.py`: undo, rewind, branch, compress, rollback, approve, deny, bg, btw, steer, goal, plan, context, resume, reasoning, yolo, queue, handoff, worktree and more. |
| opencode | `command.ts` with review, initialize, automation prompts under `plugin/command/`. |
| Command Code | 60+ including compact, context, mode, plan, goal, btw, review, loop, rc, import, effort, mcp, skills, agents, plus custom Markdown commands with `$1` and `$ARGUMENTS`. |

### 1.14 MCP

| Agent | Summary |
|---|---|
| Agentic | `mcp/` hub, stdio, http, oauth, webmcp, sampling, health, OSV package guard. |
| Hermes | `tools/mcp/` oauth, elicitation, call failures, lost-reply handling. |
| opencode | `mcp/` client, oauth, pool, resilience, lifecycle, mcp-resource tool. |
| Command Code | `cmd mcp add --transport http or stdio`, permission names `mcp__server__tool`. |

### 1.15 Session and resume

| Agent | Summary |
|---|---|
| Agentic | `threads/`, `checkpoint/` shadow git with runs, sessions, trajectory, `agent/builtin_rollback.rs`, `replay/`, `/history` and `/retry`. |
| Hermes | `/resume`, `/undo`, `/rewind`, `/branch`, `tools/checkpoint_manager.py`. |
| opencode | `session/revert.ts`, `snapshot.ts`, cross-session and session-search tools. |
| Command Code | Append-only JSONL tree per project; `/resume`, `--continue`, `/fork`, `/clone`, `/tree`, `/rewind`, `/export`, `/share`. |

### 1.16 Planning and todo

| Agent | Summary |
|---|---|
| Agentic | `plan` tool with milestones (`agent/builtin_plan.rs`, `milestones.rs`), `todo/`, `goals/`, verify gate against milestones. Plan is advisory, not a read-only mode. |
| Hermes | `todo_tool.py`, `kanban_tools.py`, `/plan`, `/goal`, `/refine`. |
| opencode | `tool/todowrite.txt`, read-only Plan agent with plan files (`plugin/plan.ts`), goal plugin with judge prompt. |
| Command Code | Plan mode: read-only, plan file in `~/.commandcode/plans/`, review UI with inline comments; `todo_write`; `/goal`. |

## 2. Agentic strengths worth keeping

- Smart approval with an LLM judge plus outbound-data and per-host consent (`approval/`).
- Egress and SSRF policy in `net/policy.rs`, OSV scanning of MCP packages, parental controls, e-stop.
- Spillover of oversized tool output (`context/spillover.rs`).
- Stable prompt and runtime note split for cache friendliness (`prompt/dynamic.rs`).
- Follow-through gate and denial gate in code, not only in prompt (`guard/promise.rs`, `guard/denial.rs`).
- Shadow-git checkpoints, bilingual UI text, frozen memory block per run.

## 3. Agentic gaps, ranked by expected impact on everyday answer quality

Format: reference path in other agent, then Agentic target, then the one-line change.

1. Follow-through guidance is a partial port. Ref: Hermes `agent/model_guidance/follow_through.py`. Target: `assets/prompts/system.md` "Finishing the job". Change: add read-your-draft-before-finishing, report-subagent-results, and approval-already-given-still-holds lines.
2. One prompt for every model. Ref: opencode `plugin/system-prompt/*.txt`, Hermes `FOLLOW_THROUGH_MODELS`. Target: `src/prompt/system.rs`. Change: append a short per-model-family block chosen from `ModelSpec`.
3. No tool-argument repair, only rejection. Ref: opencode `plugin/tool-input-repair.ts`, Hermes `tools/arg_coercion.py`. Target: `tool_registry/validate.rs`. Change: coerce stringified arrays and numbers, null for optional fields, then validate, and tell the model the correct form.
4. Malformed JSON args cost a full turn. Ref: opencode `plugin/tool-input-repair.ts`. Target: `agent/malformed_call.rs`, `llm/tool_call_parse.rs`. Change: attempt a lenient JSON repair before sending the resend message.
5. Compaction summary is unstructured. Ref: opencode `session/compaction.ts`. Target: `context/hygiene/summary_prompt.rs`. Change: use a fixed template (objective, requirements, decisions, done, active, blocked, next move, relevant files).
6. Summaries are redone from scratch. Ref: opencode `session/compaction.ts`, Command Code `/docs/context`. Target: `context/hygiene/mod.rs`. Change: feed the previous summary into the next summary as an update.
7. Budget is chars, not tokens. Ref: Hermes `agent/context_compressor.py`. Target: `context/hygiene/budget.rs`. Change: derive the trigger from model context window and token estimate instead of `HISTORY_BUDGET_CHARS=100_000`.
8. Compaction is synchronous and blocks the turn. Ref: opencode `session/compaction.ts` background summary. Target: `agent/model_error.rs`, `context/hygiene/mod.rs`. Change: start the summary at about 70% of budget in the background and swap it in at the next turn.
9. No tiered cheap trimming before summarizing. Ref: Command Code `/docs/context` tiers, Hermes tool-output pruning first. Target: `context/hygiene/`. Change: trim old tool results first, summarize only if still over budget.
10. Error taxonomy has five kinds. Ref: Hermes `agent/error_classifier.py`. Target: `llm/error_kind.rs`, `agent/model_error/failure_class.rs`. Change: add auth, billing, content-policy, payload-too-large, image-too-large, model-not-found, thinking-signature with a distinct recovery each.
11. Identical results are repeated verbatim. Ref: Hermes `agent/tool_guardrails.py` (`IDENTICAL_RESULT_STUB_MIN_CHARS=512`). Target: `guard/tool_loop/`. Change: replace a repeated payload of 512 or more chars with a short reference stub.
12. No A,B,A,B cycle detection. Ref: Hermes `agent/tool_guardrails.py`. Target: `guard/tool_loop/`. Change: detect repeating call periods up to 4 and steer instead of waiting for the failure thresholds.
13. Empty replies retried without cost awareness. Ref: Hermes `agent/empty_response_guard.py`. Target: `guard/empty_reply.rs`. Change: after two zero-output empties go straight to fallback; cut retries to 1 when run cost is high.
14. No outage retry window or long retry-after. Ref: opencode `model-retry.ts`. Target: `llm/failover.rs`, `llm/rate_limit.rs`. Change: honor retry-after up to 15 min and keep a separate bounded window for network-unreachable errors.
15. Prompt lacks rules on destructive actions and inferred authorization. Ref: opencode `plugin/system-prompt/gpt.txt`. Target: `assets/prompts/system.md` "Safety and trust". Change: add never revert others' changes, no hard resets unless asked, no authorization beyond the request.
16. Prompt lacks the mid-task steering rule. Ref: opencode `plugin/system-prompt/gpt.txt`, Hermes `STEER_CHANNEL_NOTE`. Target: `assets/prompts/system.md`, `agent/steering.rs`. Change: state that a mid-task user message is steering, not a replacement of the task.
17. Intermediate commentary has no rule. Ref: opencode `plugin/system-prompt/gpt.txt`. Target: `assets/prompts/system.md` "Talking to the user". Change: allow brief progress notes only when informative, none otherwise.
18. Deny rules do not outrank every mode. Ref: Command Code `/docs/permissions`, Hermes `approval/floors.py`. Target: `approval/gate.rs`, `approval/risk.rs`. Change: add user allow/ask/deny globs where deny wins even under allow-all.
19. Hardline command floors without obfuscation handling. Ref: Hermes `approval/detection/`. Target: `safety/threats.rs`, `safety/threat_patterns.rs`. Change: normalize quoting, ANSI-C, env-split and heredoc tricks before matching.
20. Model-reachable bypass. Ref: Command Code (yolo not switchable by the model). Target: `approval/gate.rs`. Change: verify no tool or slash path lets the model grant allow-all to itself.
21. No project trust prompt before loading folder config. Ref: Command Code `/docs/resources/security`. Target: `context_files/`, `mcp/`. Change: ask once per folder before loading its context files, hooks and MCP config.
22. Redaction is prefix regexes only. Ref: Hermes `agent/redact.py`, `agent/redact_connstr.py`, `redact_headers.py`. Target: `safety/redact.rs`. Change: add connection strings, auth headers, key=value pairs and partial-key masks.
23. Injection detection is a phrase list. Ref: Hermes `_scan_context_content`, `tools/skills_guard.py`. Target: `safety/injection.rs`, `skills/fence.rs`. Change: scan context files, skills and MCP descriptions at load with invisible-character and role-spoof checks.
24. Plan is advisory. Ref: Command Code `plan-mode`, opencode `plugin/plan.ts`. Target: `agent/builtin_plan.rs`. Change: add a read-only plan mode that blocks Write and External tools until the user approves the plan.
25. Spillover has no retention. Ref: opencode `tool-output.ts` (7 days, 2000 lines or 50 KiB), Command Code middle-out truncation. Target: `context/spillover.rs`. Change: purge old spill files and truncate previews from the middle.
26. Slash commands are UI shortcuts only. Ref: Hermes `hermes_cli/commands.py`, Command Code docs. Target: `app/ui/js/slash.js`. Change: add compact, context, undo, steer, plan, status and queue backed by existing agent functions.
27. No context breakdown view. Ref: Command Code `/context`, Hermes `/context`. Target: `app/ui/js/slash.js`, `agent_host/`. Change: show tokens by prompt, tools, history, memory.
28. Subagent results are not receipted or resumable. Ref: Hermes `agent/subagents/` (receipts, effect fence, auto-resume). Target: `delegate/`. Change: record a receipt per delegated run and resume interrupted ones.
29. No subagent depth limit or delegation-when-asked rule. Ref: opencode `session/subagent-depth.ts`. Target: `delegate/budget.rs`, `assets/prompts/system.md`. Change: cap nesting depth and tell the model to delegate only when it pays off.
30. Background process handling is timeouts only. Ref: Hermes `tools/process_registry.py`, Command Code shell tool (vendor claim). Target: `code/`. Change: add start, poll with cursor, and kill, with honest exit codes.
31. Skills are not pinned through compaction. Ref: Command Code `/docs/context`. Target: `context/hygiene/`. Change: keep used skill bodies verbatim in the preserved head.
32. Headless CLI has no stable exit codes. Ref: Command Code docs (codes 3 to 11, 130). Target: `crates/agentic-cli/src/stderr_ui.rs`. Change: map auth, permission, rate limit, connection, max-steps to distinct codes.
33. No PreToolUse and Stop hook that can veto. Ref: Command Code `/docs/hooks`. Target: `agent/hook_gate.rs`. Change: confirm hooks can deny a call and force a revision with a retry cap of 3; add if missing.
34. Untrusted goal and process output not uniformly fenced. Ref: opencode `plugin/goal/*.txt`, Command Code shell tool. Target: `safety/fence.rs`, `goals/`. Change: wrap goal text and subprocess output in the untrusted fence.
35. Session branching missing. Ref: Command Code `/fork`, `/tree`, Hermes `/branch`. Target: `threads/`. Change: add fork from a message with a parent link.

## 4. Top 10 by everyday answer quality

1, 2, 5, 6, 3, 4, 10, 11, 15, 16 from the list above.
