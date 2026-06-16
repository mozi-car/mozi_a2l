# Vendored DanielT A2L Sources

This directory vendors the upstream DanielT A2L projects so Mozi can patch A2L
formatting and expose stable internal APIs without waiting for upstream changes.

## Sources

- `a2lfile/`: vendored from `https://github.com/DanielT/a2lfile`
- `a2ltool/`: vendored from `https://github.com/DanielT/a2ltool`

Both projects are licensed as `MIT OR Apache-2.0`; keep `LICENSE-MIT` and
`LICENSE-APACHE` files when modifying or redistributing this source.

## Local integration

- `src-tauri/Cargo.toml` uses `third_party/danielt/a2lfile/a2lfile` as a path dependency.
- `third_party/danielt/a2ltool/Cargo.toml` is patched to use the same local `a2lfile`.
- Mozi code should access these projects through `src-tauri/src/a2l/backend.rs`.

## Formatting patch points

- `third_party/danielt/a2lfile/a2lfile/src/writer.rs`: low-level A2L text writer.
- `third_party/danielt/a2lfile/a2lfile/src/loader.rs`: parse/write entry points.
- `third_party/danielt/a2ltool/src/creator/mod.rs`: ELF-to-A2L create/update logic.
- `src-tauri/src/a2l/writer.rs`: current Mozi INCA-style generator.

Keep semantic operations in `a2lfile`/`a2ltool` and keep Mozi-specific output
style behind Mozi formatter/backend adapters.
