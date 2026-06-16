# ADR 0004: Vendor DanielT a2lfile/a2ltool as A2L Core

## Status

Accepted

## Context

Mozi needs robust A2L parsing, merging, checking, updating, and generation for
large automotive ECU projects. The existing hand-written A2L code is useful for
our INCA-like output style, but it should not become a full replacement for a
mature ASAP2 implementation.

DanielT's `a2lfile` and `a2ltool` already implement most of the required A2L
semantics. We need local source access because Mozi has stricter formatting
requirements than the upstream default output.

## Decision

Vendor the upstream sources under `third_party/danielt/`:

- `third_party/danielt/a2lfile`
- `third_party/danielt/a2ltool`

Use the vendored `a2lfile` as a local path dependency from `src-tauri`.
Expose Mozi-owned API boundaries in `src-tauri/src/a2l/backend.rs` so GUI, CLI,
tests, and future workspace crates do not call upstream implementation details
directly.

## Consequences

- Mozi can patch A2L writer formatting locally.
- GUI and CLI can share one backend API for parse/merge/check/create/update.
- Upstream syncs become explicit vendor updates instead of invisible crate bumps.
- License files must remain with vendored source.

## Follow-up

- Move ELF-to-A2L creation logic from `a2ltool/src/creator` behind Mozi service APIs.
- Add Mozi formatter tests using `VCU_INCA_XX.a2l` as the reference style.
- Prefer direct-to-file generation for large A2L output to avoid GUI memory pressure.
