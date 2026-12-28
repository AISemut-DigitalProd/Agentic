#!/usr/bin/env bash
set -euo pipefail

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly BUNDLE_DIR="$REPO_ROOT/target/release/bundle"
readonly CLI_BINARY="$REPO_ROOT/target/release/agentic"
readonly INSTALLER_PATTERNS=("deb/*.deb" "rpm/*.rpm" "appimage/*.AppImage")
readonly CHECKSUM_FILE="SHA256SUMS"

usage() {
  echo "usage: $0 <version-tag> <output-dir>" >&2
  exit 1
}

copy_installers() {
  local output_dir="$1" pattern file found=0
  for pattern in "${INSTALLER_PATTERNS[@]}"; do
    for file in $BUNDLE_DIR/$pattern; do
      [[ -f "$file" ]] || continue
      local asset_name
      asset_name="$(basename "$file")"
      cp "$file" "$output_dir/${asset_name// /.}"
      found=1
    done
  done
  ((found)) || { echo "no installers found in $BUNDLE_DIR" >&2; exit 1; }
}

package_cli() {
  local version_tag="$1" output_dir="$2"
  [[ -x "$CLI_BINARY" ]] || { echo "missing $CLI_BINARY" >&2; exit 1; }
  tar -czf "$output_dir/agentic-cli-${version_tag}-linux-$(uname -m).tar.gz" \
    -C "$(dirname "$CLI_BINARY")" "$(basename "$CLI_BINARY")"
}

write_checksums() {
  local output_dir="$1"
  (cd "$output_dir" && sha256sum -- * >"$CHECKSUM_FILE")
}

main() {
  [[ $# -eq 2 ]] || usage
  local version_tag="$1" output_dir="$2"
  mkdir -p "$output_dir"
  copy_installers "$output_dir"
  package_cli "$version_tag" "$output_dir"
  write_checksums "$output_dir"
  ls -1 "$output_dir"
}

main "$@"
