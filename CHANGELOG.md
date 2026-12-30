# Changelog

All notable changes to this project are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- The agent's instructions are rewritten as a clear behavior guide: who it is, how it works (understand, plan, act, check, answer), how it thinks, how it talks to the user, tool use, safety, and plain Do and Don't lists.
- The agent replies in the language the user writes in and leads with the answer instead of a report about it.
- Simple requests are answered directly; a plan is made only for multi-step tasks.
- Desktop and file tool descriptions describe the Linux tools (tesseract OCR, desktop entries) instead of macOS.
- When every configured model is a free one (`:free` or `openrouter/free`), the background memory review is skipped and long histories are shortened offline, so the shared free daily quota goes to the task itself.

### Added

- The model's reasoning stays in the step list as a collapsible "Pemikiran" row after it finishes.
- A follow-through check: a final reply that only announces its next step is sent back once to do that work.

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
