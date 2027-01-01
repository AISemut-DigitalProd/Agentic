# Changelog

All notable changes to this project are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- OpenUI charts render with a vendored ECharts 5.6.0 (bar, line, area, scatter, donut, candlestick, multi-series) themed from the page tokens, with tooltips, min/max markers, zoom on long series and a collapsible data table. The specs accept the shapes models usually send: `labels`/`values`, row objects, OHLC objects, `[ts, o, h, l, c]` arrays, `series`/`datasets` lists and a nested Chart.js-style `data` object.
- `render_html` inlines ECharts and Chart.js when a page uses them, so charts work offline in the app. The judge flags external `<script src>` and tiny pages as a broken card, and the render result says so.
- Chat UI: syntax highlighting with a bundled highlight.js, a copy button on code blocks and refreshed message, composer, step and result styling.
- Permission rules: `permissions.json` in the app data folder holds `deny`, `ask` and `allow` lists of `{"tool", "match"}` globs. Deny beats every mode including allow-all, `--yes` and smart approval; ask always prompts; allow skips the prompt except for External actions.
- Project trust: a folder's `AGENTS.md`, `.agentic/shell-hooks.json` and `.mcp.json` load only after the folder is trusted. `agentic trust [path]` records trust; untrusted folders are skipped with one notice line.
- Repeated-call guard: a third identical tool call in one run is not executed and the model is told to answer with what it has or change approach; `web_search` is refused after 8 calls in a run.
- `agentic run --fork <run-id>` starts a new run from a copy of a saved run's history with the new task; the original run stays unchanged. It cannot be combined with `--resume` or `--continue`.
- Command deobfuscation: shell commands are normalized before risk classification (base64 piped to a shell, `eval "$(...)"`, hex and octal escapes, `$'...'` quoting, quote and backslash splitting, `${IFS}`, `$(echo ...)`). An obfuscated command gets the same risk as its plain form, and a command that runs a payload it cannot decode statically is External and needs approval. `dd of=/dev/...`, `chmod 777 /` and `curl | sh` are now classified External.
- Skill pinning: `agentic skills pin <name>`, `agentic skills unpin <name>` and `agentic skills list`. Pinned skills are listed first, are never archived by the curator, and the agent cannot delete, patch or evolve them.
- Custom slash commands: `<name>.md` files in the app data `commands/` folder (and `.agentic/commands/` in trusted projects) expand `agentic run "/<name> args"` into the task, replacing `$ARGUMENTS`. Unknown `/x` is passed through unchanged. `agentic commands` lists them.
- Unbacked-claim gate: when a final answer says a file was changed or code was run but no write or execute tool succeeded in that run, the agent is sent back once to do the work for real or to say plainly that nothing was changed.
- After the user declines an action, any further code-execution or External action in that run ends it with an honest final answer instead of asking again, matching how modern agents stop and wait after a rejection.
- Testing a model connection also checks tool calling: the result says whether the model calls a tool or the agent will fall back to the slower JSON action mode.
- Sandboxed MCP servers and shell hooks: stdio MCP servers and shell hooks run inside a bubblewrap sandbox. Project entries are sandboxed by default, each entry takes `sandbox` and `sandbox_network` options, the app data folder is hidden, and an entry that needs the sandbox is refused when bwrap is missing.
- A trusted project's `.mcp.json` is loaded in the desktop app next to the global servers. Its servers run sandboxed and cannot replace a global server of the same name.
- Compaction is token-aware: history compacts once it passes 60% of the model's context window (the old character and message limits stay as a fallback). `agentic compact <run-id>` and `/compact` in the desktop app compact a run on demand.
- Free image generation: when no image model is configured, `generate_image` uses the keyless AI Horde queue (AlbedoBase XL SDXL, up to 4 minutes) and falls back to the keyless Pollinations API (one image per 45 seconds). WebP results are saved and shown like JPEG and PNG. Each image is saved under `artifacts/images` and shown in chat as an image card.
- `agentic run` can generate images and read PDFs, scans and archives; the CLI now wires the same document service as the desktop app.
- Complete-answer gate: after building a chart, page or image, a final answer shorter than 350 characters is sent back once for a full explanation.
- Number check: a final answer that quotes prices or amounts no tool printed in that run, including outputs already compacted into the observation store (checked with their written precision and units such as K, million or miliar) is sent back once to compute them in `execute_python` and rewrite the answer with the printed values.
- Complete-answer check: after any done-time check sends an answer back, a rewrite that is less than half as long as the rejected answer is sent back once to restore every section instead of shortening it.
- `render_openui` rejects a chart whose `labels` count differs from its values or candles and tells the model how to resend it, instead of drawing the points against the wrong dates.
- Step timeline: each run's steps are shown as a card with a status dot, icon badges, a connector line and a highlighted running step. Tool lines such as `search_skills`, `tool_search`, `generate_image`, `render_html` and `list_dir` read as a plain verb, a tool tag and a short argument.

### Changed

- The system prompt asks for complete answers (reasoning, numbers, caveats, headings) instead of one or two sentences, and asks the model to explain each chart it renders with its data source.
- The learn-skill draft notice is no longer shown in chat; drafts are still saved automatically.
- The unbacked-claim gate counts `generate_image` as real work, and the done-time gates keep their one-time flags in a single `DoneGates` record.
- The agent checks its own output cards with `inspect_visual` instead of `read_file`, which cannot open the artifacts folder.
- The free image service now draws the prompt as written instead of rewriting it, so details such as "a cat reading a book" are kept. The `generate_image` description asks for a short English prompt of 15 to 30 words, subject and action first, and prompts sent to the free service are cut to their leading sentences within 32 words, because long prompts make the free model drop the action.
- After `generate_image` the agent is told it has not seen the picture, so the answer states what was requested and that the model can miss details instead of describing the prompt as the result. The image prompt rule now matches the 15 to 30 word schema.
- The follow-through gate also catches a final answer that is only one announcement sentence ("Saya akan mengambil data ... lalu membuat chart ..."), so the run continues instead of ending without the chart.
- `web_extract` samples long JSON arrays evenly to 90 points and allows 16,000 characters for JSON, so a 30-day CoinGecko series arrives whole instead of being cut after about nine days. The first, last, lowest and highest points are always kept, epoch-millisecond timestamps are shown as UTC dates, and the note gives the date range and the source spacing, so charts label each point with its real date and quote the true low and high.
- The `web_extract` cache key now carries an extraction format version, so a change to how pages are extracted is never hidden behind an hour of stale cached results.
- OpenUI components accept their fields inside a React-style `props` object, so a `line_chart` sent as `{"type", "props": {"labels", "values"}}` draws its chart instead of "No chart data." and a card keeps its title.
- A render that the self-judge marks as broken now counts as a failed action, so the failure gate stops a final answer that calls the broken card finished until the card is rendered again cleanly.
- The chart rule asks the model to chart every point the tool returned with its own date and time, and to name only high, low, start and end prices that are points in the chart, so the answer text and the chart agree.
- When an answer splits a period into phases, the chart rule asks for each phase's opening, closing, low and high to be computed in `execute_python` from that phase's points only.
- The follow-through gate answers a second announcement-only reply with a stronger nag that asks for a tool call and no text, instead of accepting it as the final answer.
- The chart rule asks to assign points to phases by calendar day, to `assert` that the phase lows and highs match the overall low and high, to send one label per value, and to chart daily groups as candlesticks so the intraday low and high stay visible.
- OpenUI `kpi_grid` accepts `cards`, `stats`, `kpis` or `metrics` lists and `title`/`name` labels, so stat cards no longer render as "No stats to show".
- Numbered lists in chat answers keep their own numbers when the model splits them with bullet lists, instead of restarting every item at "1.".
- Model retry warnings no longer close the step timeline, so one run stays in one card instead of many "1 step" cards.
- OpenUI cards without a title take the first component's title (no more generic "OpenUI" heading), and a lone component sent without a `components` array is accepted.
- Image requests: `generate_image` is called directly (the app already asks for approval), and when no image model is tagged the agent draws a responsive, detailed SVG illustration with `render_html` instead of stopping.
- The agent's instructions are rewritten as a clear behavior guide: who it is, how it works (understand, plan, act, check, answer), how it thinks, how it talks to the user, tool use, safety, and plain Do and Don't lists.
- The agent replies in the language the user writes in and leads with the answer instead of a report about it.
- Simple requests are answered directly; a plan is made only for multi-step tasks.
- Desktop and file tool descriptions describe the Linux tools (tesseract OCR, desktop entries) instead of macOS.
- Model setup is provider first: pick a provider, paste the API key and pick a model from the list the provider returns for that key. The URL field shows only for Custom.
- A model retry keeps the same step number and shows a short error without the "All models failed" prefix or log path.
- Switching provider no longer carries the previous provider's saved key to the new one.
- When every configured model is a free one (`:free` or `openrouter/free`), the background memory review is skipped and long histories are shortened offline, so the shared free daily quota goes to the task itself.
- Models live on one "Model AI" page: a list of connections, each with its own provider, key and backup keys. Add, edit, remove or make any of them primary; the order is the fallback chain.
- The first-run card in chat opens the same add-model form and returns to chat after the first save.
- Settings no longer holds a model card. It shows the primary model with a "Kelola model" button, and embeddings, sandbox and Mixture of Agents sit under "Lanjutan".
- The old "Model AI" page is now "Hemat & katalog" with saving mode and the model catalog only.
- The chat model picker hides "Otomatis" when only one model exists and ends with "Kelola model…".

- A reply with no tool call is the final answer. The prompt now tells the model to answer in plain text when finished (the `done` action still works), to batch independent tool calls, and not to narrate calls the user can already see.
- The default step budget is 90. At 80% the model is told to stop discovery and finish, and it gets one last call after the limit before the run pauses.
- Model retries wait with jittered exponential backoff (2s up to 60s) and honor a Retry-After hint; errors are sorted into rate limit, overloaded, quota, auth, context overflow or other in one place.
- The JSON action catalog is sent only to models without native tool calling, so tool-calling models see a short prompt and real tools.
- On the last allowed step a reply with text is taken as the final answer even if it also asks for tools.
- Long histories are compressed later (60 messages or 100k characters) into a sectioned summary: objective, requirements, decisions, work state, next move, files and URLs.
- A web search that returns nothing no longer counts as gathered evidence, so the agent cannot answer from an empty page.
- The CLI prints the final answer once.
- The reply footer shows only the run time; the step count stays in the step group.

### Added

- A short "Beralih ke model" line shows when the agent moves to another model.
- The model's reasoning stays in the step list as a collapsible "Pemikiran" row after it finishes.
- Z.ai (GLM) provider preset.
- The model list is loaded from the provider's `/models` endpoint with the entered or saved key.
- A follow-through check: a final reply that only announces its next step is sent back once to do that work.
- Slash commands in the chat box: /new, /stop, /retry, /model, /models, /settings, /skills, /memory, /history, /usage, /copy and /help, with a filtered menu while typing.

## [0.1.1]

### Security

- IPC is accepted only from the app's own panels.
- zbus is updated to 6.9.0 for RUSTSEC-2026-0724.
- URL hosts are parsed the way the browser parses them.
- URL tools called from scripts need consent.
- Telegram approvals show the action details, are bound to the pending action and are accepted only from the chat they were sent to.
- Audio and PDF temp files are kept in private directories and removed after use.
- Sandbox binds that expose the app data directory are refused.
- `agentic serve` caps header size and concurrent connections and warns on non-loopback binds.
- More payment, wallet and account sites are treated as sensitive.

### Fixed

- The app self-test passes again and runs in CI.
- `agentic doctor` no longer requires a browser.

### Performance

- Optimized release profile.
- Thread summaries are cached and the journal is read from its tail.
- Parental profile and policy files are reused between idle ticks.
- Output previews are not reloaded when their source is unchanged.
- Redundant visit writes are skipped and page indexing runs off the async runtime.

## [0.1.0]

First public release.

### Added

- Linux desktop app with a tabbed browser and an agent panel in Side, Split and Full Tab layouts.
- Bring-your-own-key model setup for any OpenAI-compatible endpoint, with connection testing, key rotation and a model registry.
- Provider presets (OpenRouter, OpenAI, Groq, DeepSeek, Mistral, xAI, Together, Fireworks, Gemini, Ollama, LM Studio) that fill the model URL in Settings.
- Local CLI agents (such as Claude Code or Codex) selectable as models.
- Approval prompts before sensitive actions, a sandbox, an emergency stop and a parental mode with a PIN.
- Pause and stop controls for running tasks.
- Session replay and recorder, result summary cards with sources, and live token usage.
- MCP client and server support, skills, hooks and scheduled tasks.
- Headless `agentic` CLI with `run`, `serve`, `mcp`, `export-trajectory` and `doctor` commands.
- `.deb`, `.rpm` and AppImage installers.

[Unreleased]: https://github.com/AISemut-DigitalProd/Agentic/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/AISemut-DigitalProd/Agentic/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/AISemut-DigitalProd/Agentic/releases/tag/v0.1.0
