#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ELF_PATH="${1:-$ROOT_DIR/CORTEXM_S32G27X_car_sw.elf}"
SMOKE_OUT="$ROOT_DIR/.scratch/verify_smoke.a2l"

cd "$ROOT_DIR"
mkdir -p .scratch

cargo test --manifest-path third_party/danielt/a2ltool/Cargo.toml --lib
cargo check --manifest-path src-tauri/Cargo.toml --bins
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo test --manifest-path src-tauri/Cargo.toml --test a2l_generation
npm --prefix src run build

if [[ -f "$ELF_PATH" ]]; then
  cargo run --manifest-path src-tauri/Cargo.toml --bin elf_diag -- "$ELF_PATH" | sed -n '1,8p'
  cargo run --manifest-path src-tauri/Cargo.toml --bin a2l_smoke -- "$ELF_PATH" "$SMOKE_OUT" 300
  cargo run --manifest-path src-tauri/Cargo.toml --bin a2l_ops -- check "$SMOKE_OUT"
else
  echo "skip ELF smoke: $ELF_PATH not found"
fi
