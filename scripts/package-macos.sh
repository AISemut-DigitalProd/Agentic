#!/usr/bin/env bash
set -euo pipefail

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly TARGET_DIR="${MACOS_TARGET_DIR:-$REPO_ROOT/target}"
readonly OUT_DIR="$REPO_ROOT/dist/macos"
readonly APP_NAME="MochiAgent"
readonly BIN_NAME="mochi-agent"
readonly VERSION="0.1.1"
readonly ARCH="$(uname -m)"
readonly APP_BUNDLE="$OUT_DIR/${APP_NAME}.app"
readonly DMG_PATH="$OUT_DIR/MochiAgent-${VERSION}-${ARCH}.dmg"
readonly STAGING_DIR="$OUT_DIR/dmg-staging"

cd "$REPO_ROOT"

CARGO_TARGET_DIR="$TARGET_DIR" \
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" \
CARGO_PROFILE_RELEASE_LTO=thin \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=4 \
cargo build --release -p app --features tauri/custom-protocol

rm -rf "$APP_BUNDLE" "$STAGING_DIR" "$DMG_PATH"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources" "$STAGING_DIR"

cp "$TARGET_DIR/release/app" "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"
cp "$REPO_ROOT/app/icons/icon.icns" "$APP_BUNDLE/Contents/Resources/icon.icns"

cat >"$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleExecutable</key>
  <string>${BIN_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>icon.icns</string>
  <key>CFBundleIdentifier</key>
  <string>id.mochiagent.desktop</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.productivity</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSMicrophoneUsageDescription</key>
  <string>MochiAgent uses the microphone for optional voice input.</string>
</dict>
</plist>
EOF

codesign --force --deep --sign - "$APP_BUNDLE"
codesign --verify --deep --strict "$APP_BUNDLE"

cp -R "$APP_BUNDLE" "$STAGING_DIR/"
ln -s /Applications "$STAGING_DIR/Applications"
hdiutil create -volname "$APP_NAME" -srcfolder "$STAGING_DIR" -ov -format UDZO "$DMG_PATH"
rm -rf "$STAGING_DIR"

shasum -a 256 "$DMG_PATH"
ls -lh "$APP_BUNDLE/Contents/MacOS/$BIN_NAME" "$DMG_PATH"
