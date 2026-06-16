#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT_DIR/src-tauri"
cargo tauri build --bundles appimage

APPIMAGE="$ROOT_DIR/src-tauri/target/release/bundle/appimage/mozi.-a2l_0.1.0_amd64.AppImage"
if [[ -f "$APPIMAGE" ]]; then
  ls -lh "$APPIMAGE"
else
  echo "AppImage was not created: $APPIMAGE" >&2
  exit 1
fi
