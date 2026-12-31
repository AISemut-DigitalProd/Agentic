# Global Coding Rules


## Zero Comments (All Files)

Never write comments in any file of any project, whether source code or not. This includes code files, config files (`.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.ini`, `.env`), shell scripts, Dockerfiles, SQL, CSS, HTML, and Markdown (`<!-- -->`).

- No inline comments, block comments, TODOs, FIXMEs, docstrings, or commented-out code.
- When editing a file that already has comments, do not add new ones.
- Rely strictly on clear, descriptive names for variables, functions, keys, and files.

## Clean Code (All Code)

All code must be neat, readable, and consistent.

- Follow the project's existing style and formatter (Prettier, ESLint, Black, gofmt, etc.); if none exists, use the language's standard convention.
- Consistent indentation, spacing, and naming style throughout a file and project.
- Small, focused functions that each do one thing; avoid deep nesting by using early returns.
- No dead code, unused imports, unused variables, or leftover debug output (`console.log`, `print`, etc.).
- No duplicated logic; extract shared code into reusable functions or modules.
- No magic numbers or strings; use named constants.
- Group and order imports cleanly, and keep related code together.

## Strict 200-Line Limit (Source Code Only)

Every source code file must stay under 200 lines. Before writing or modifying a code file, check its line count. If it approaches or exceeds 200 lines, split the logic into smaller, modular files immediately. This limit does not apply to non-code files (such as `.md`, `.json`, `.yaml`, `.env`, config files), chat responses, explanations, or architectural planning.