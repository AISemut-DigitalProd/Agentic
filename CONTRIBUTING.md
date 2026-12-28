# Contributing

Thanks for helping improve AISemut Agentic.

## Setup

1. Install Rust stable with [rustup](https://rustup.rs).
2. Install the system libraries listed in the README.
3. Run the app with `cargo run -p app`.

## Code rules

The project keeps a few strict rules, and `./scripts/check.sh` enforces them:

- **No comments** in any file. Use clear names instead.
- **Every source file stays under 200 lines.** Split modules before they grow past it.
- **Formatted and lint-free:** `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **No magic numbers or strings.** Use named constants.
- **User-facing text** lives in `crates/agentic-core/src/ui_text/`, not inline in logic.

## Before opening a pull request

```bash
./scripts/check.sh
```

It runs formatting, clippy, all tests, the line limit and the comment check. CI runs the same script.

## Pull requests

- Keep one logical change per pull request and per commit.
- Write commit messages in the `type(scope): summary` style, for example `fix(agent): stop without freezing the UI`.
- Add or update tests for behavior changes.
- For UI changes, add a screenshot to the pull request.
- Changes to approvals, sandboxing, secrets or parental mode need a short note on the security impact.

## Reporting bugs

Use the issue templates. For security problems, follow [SECURITY.md](SECURITY.md) instead.

## License

By contributing, you agree that your contributions are licensed under the [Apache License 2.0](LICENSE).
