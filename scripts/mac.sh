#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/_lib.sh
load_env

# Builds the desktop app for this Mac and installs it into /Applications.
# There's no Developer ID cert, so the bundle is ad-hoc signed ("-" in
# tauri.conf.json) — enough for Apple Silicon to run it. A local build never
# gets the quarantine flag, but we strip it anyway so Gatekeeper never shows
# "cannot be opened" / "is damaged".

[ "$(uname)" = "Darwin" ] || { err "macOS only"; exit 1; }
require_cli pnpm "install via 'npm i -g pnpm' or 'brew install pnpm'"
require_cli cargo "install via https://rustup.rs"

step "Building Transcribe.app"
pnpm tauri build --bundles app,dmg

BUNDLE="src-tauri/target/release/bundle"
APP="$BUNDLE/macos/Transcribe.app"
[ -d "$APP" ] || { err "no bundle at $APP"; exit 1; }

step "Verifying signature"
codesign --verify --deep --strict "$APP" && ok "signature valid"

step "Installing to /Applications"
pkill -x transcrape 2>/dev/null || true
rm -rf /Applications/Transcribe.app
cp -R "$APP" /Applications/
xattr -dr com.apple.quarantine /Applications/Transcribe.app 2>/dev/null || true
ok "/Applications/Transcribe.app"

DMG="$(ls "$BUNDLE"/dmg/*.dmg 2>/dev/null | head -1 || true)"
[ -n "$DMG" ] && ok "dmg: $DMG (unsigned by Apple — on other Macs run: xattr -dr com.apple.quarantine /Applications/Transcribe.app)"
say "open with: open /Applications/Transcribe.app"
