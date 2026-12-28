#!/usr/bin/env bash
set -euo pipefail

readonly MAX_LINES=200
readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly CODE_EXTENSIONS=(rs js ts html css sh)

cd "$REPO_ROOT"

list_project_files() {
  local extension="$1"
  find . -type f -name "*.${extension}" \
    -not -path './target/*' -not -path './target-agents*' -not -path './docs/*' -not -path './.git/*' -not -path './.claude/*'
}

check_line_limit() {
  local violations=0
  local extension file lines
  for extension in "${CODE_EXTENSIONS[@]}"; do
    while IFS= read -r file; do
      lines=$(wc -l <"$file")
      if ((lines >= MAX_LINES)); then
        echo "line limit exceeded (${lines}): ${file}"
        violations=1
      fi
    done < <(list_project_files "$extension")
  done
  return "$violations"
}

report_matches() {
  local label="$1" pattern="$2" extension="$3"
  local matches
  matches=$(list_project_files "$extension" | xargs -r grep -nHE "$pattern" || true)
  if [[ -n "$matches" ]]; then
    echo "${label}:"
    echo "$matches"
    return 1
  fi
}

check_no_comments() {
  local violations=0
  report_matches "rust comments" '^\s*(//|/\*|\*/)' rs || violations=1
  report_matches "toml comments" '^\s*#' toml || violations=1
  report_matches "html comments" '<!--' html || violations=1
  report_matches "js comments" '^\s*(//|/\*)' js || violations=1
  report_matches "css comments" '^\s*/\*' css || violations=1
  report_matches "json comments" '^\s*//' json || violations=1
  report_matches "markdown comments" '<!--' md || violations=1
  return "$violations"
}

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
check_line_limit
check_no_comments
echo "check.sh: all checks passed"
