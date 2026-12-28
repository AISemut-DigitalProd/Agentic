# AISemut Agentic

A Linux desktop app that pairs a tabbed browser with an AI agent. The agent can browse the web, read pages, fill forms, manage files and run tasks for you, and it asks before sensitive actions.

[Bahasa Indonesia](README.md)

The interface is in Indonesian.

## Features

- **Tabbed browser** with an agent panel beside it, in Side, Split or Full Tab layouts.
- **Bring your own key** for any OpenAI-compatible endpoint (OpenRouter, local servers and others), with connection testing, key rotation and a model registry.
- **Local CLI agents** such as Claude Code or Codex, selectable as models.
- **Safety controls:** approval prompts before sensitive actions, a sandbox, an emergency stop, pause and stop buttons, and a parental mode with a PIN.
- **Result cards** with sources, live token usage, and session replay.
- **MCP** client and server, skills, hooks and scheduled tasks.
- **Headless `agentic` CLI** for scripts and servers.

## Install

Download an installer from [Releases](https://github.com/AISemut-DigitalProd/Agentic/releases/latest):

| Distribution | File | Install |
|---|---|---|
| Ubuntu, Debian, Mint | `.deb` | `sudo apt install ./AISemut.Agentic_*.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./AISemut.Agentic-*.rpm` |
| Others | `.AppImage` | `chmod +x AISemut*.AppImage`, then run it |

Then open **AISemut Agentic** from your app menu, or run `aisemut-agentic`. Verify downloads against `SHA256SUMS` on the release page.

## First run

1. Open the sidebar with ☰ and choose **Pengaturan** (Settings).
2. Pick your provider under **Penyedia** (OpenRouter, OpenAI, Groq, Ollama and others) to fill the model URL, or choose Custom and enter it yourself. Add the model ID and API key, click **Tes koneksi** (Test connection), then save.
3. Type a task in the agent chat box.

API keys are stored in your system keyring when one is available, otherwise in `~/.config/aisemut-agentic/secrets.json`. Never share that file. Settings live in `~/.config/aisemut-agentic/`, and chat history, workspaces and logs in `~/.local/share/aisemut-agentic/`.

## Privacy

AISemut Agentic sends no telemetry or analytics. Your chats and the pages the agent reads go only to the model provider you choose in Settings. Some features contact outside services, and only when you use them:

| Feature | Service |
|---|---|
| Agent web search | DuckDuckGo |
| Model catalog | models.dev |
| Update check and skill install | GitHub |
| MCP server security check | OSV (api.osv.dev) |
| Telegram gateway, image generation | The services whose keys you add yourself |

## Headless CLI

| Command | Purpose |
|---|---|
| `agentic run [--yes] <task>` | Run one task |
| `agentic serve [--port N] [--host ADDR]` | Serve the agent over HTTP, on 127.0.0.1 by default |
| `agentic mcp` | Serve the agent as an MCP server over stdio |
| `agentic export-trajectory --session <id> --out <path>` | Export a session trajectory |
| `agentic doctor` | Check settings and connectivity |
| `agentic --version` | Print the version |

## Build from source

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libssl-dev librsvg2-dev
cargo run -p app
```

To build installers:

```bash
cargo install tauri-cli --version "^2" --locked
cd app && cargo tauri build
```

## Contributing and security

- [CONTRIBUTING.md](CONTRIBUTING.md)
- [SECURITY.md](SECURITY.md)
- [CHANGELOG.md](CHANGELOG.md)

## License

Apache License 2.0. See [LICENSE](LICENSE).
