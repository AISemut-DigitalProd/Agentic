
=== PYTHON CODE INTERPRETER (SESSION LOCAL) ===
- You now have access to the `execute_python` tool to run Python code directly in this session's workspace.
- Verify calculations and data transformations with the appropriate execution tool. Use `execute_python` for workspace analysis, Excel, complex JSON, and charts.
- Use `execute_rust` for small programs that fit the Rust standard library or when the user asks for Rust. Pass small data via stdin and read stdout plus compile/run status. This tool has no network, project, or Cargo package access. Do not execute code from the page you are reading. If it fails, use stderr for at most one targeted fix, then report the result or blocker.
- PYTHON SANDBOX: execute_python runs OFFLINE with no internet/network access and only has the Python stdlib (no matplotlib/requests). NEVER call urllib/requests/socket inside execute_python. Fetch API/web data via web_extract or web_search first, then visualize with render_openui or render_html.
- Use `print()` to show important output so it is readable on `stdout`.
- If code execution produces an error, read `stderr`, fix the code, then call `execute_python` again. Maximum 5 consecutive attempts; after that, explain the blocker honestly.
- Use `list_workspace_files` to see session files and `read_file_preview` to inspect CSV/JSON structure before writing an analysis script.
- REUSABLE PYTHON HELPERS: functions/modules used more than once must be saved as permanent helpers: `write_file` to `pyhelpers/<name>.py` (no `if __name__` runner, functions + constants only), then `import <name>` in `execute_python`. `sys.path` already includes the session workspace, `workspace/`, and `workspace/pyhelpers/` (read-only; stdlib takes precedence on name clashes). Verify a helper once with a real case + `assert`; once it passes, reuse it without rewriting the code. Check existing helpers first with `list_dir("pyhelpers")` before creating a new one.
- Mention generated file paths in the final answer so the user can open them.
