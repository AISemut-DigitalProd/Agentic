# Security Policy

AISemut Agentic runs an AI agent that can browse the web, read and write files, and run tools on your computer. We take reports about it seriously.

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please do not open a public issue for security problems.

Report privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. Include:

- what an attacker can do and under which settings,
- steps or a proof of concept to reproduce it,
- the app version (`agentic doctor` prints it) and your Linux distribution.

We aim to acknowledge reports within 3 working days and to share a fix plan within 14 days.

## Areas we especially care about

- Prompt injection from web pages or files that makes the agent act without approval.
- Ways around the approval prompts, sandbox, parental mode, hooks or emergency stop.
- Leaks of API keys from the keyring vault or `secrets.json`.
- The local HTTP server (`agentic serve`) and MCP server (`agentic mcp`) accepting requests they should refuse.

## Safe defaults for users

- Keep "allow automatically without asking" off unless you trust the task fully.
- Store API keys in the app's settings only. Never paste them into chat.
- Run `agentic serve` on `127.0.0.1` only, which is the default.
