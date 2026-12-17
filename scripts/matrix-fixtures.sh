#!/usr/bin/env bash
set -euo pipefail

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly FIXTURE_DIR="${REPO_ROOT}/fixtures/live"
readonly FIXTURE_HOST="127.0.0.1"
readonly FIXTURE_PORT="${AGENTIC_FIXTURE_PORT:-8765}"
readonly MESSY_DIR="${HOME}/Documents/agentic-matrix-c27"
readonly MESSY_FILES=(invoice-march.pdf invoice-april.pdf holiday-01.jpg holiday-02.png notes-meeting.txt budget-2026.csv)

serve_pages() {
  echo "Serving ${FIXTURE_DIR} at http://${FIXTURE_HOST}:${FIXTURE_PORT}/"
  exec python3 -m http.server "$FIXTURE_PORT" --bind "$FIXTURE_HOST" --directory "$FIXTURE_DIR"
}

seed_files() {
  mkdir -p "$MESSY_DIR"
  local name
  for name in "${MESSY_FILES[@]}"; do
    printf 'matrix fixture %s\n' "$name" >"${MESSY_DIR}/${name}"
  done
  echo "Seeded ${#MESSY_FILES[@]} files into ${MESSY_DIR}"
}

print_usage() {
  echo "usage: $(basename "$0") serve|seed-files"
}

case "${1:-}" in
  serve) serve_pages ;;
  seed-files) seed_files ;;
  *) print_usage && exit 1 ;;
esac
