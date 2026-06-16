# mozi-elf

`mozi-elf` is the standalone ELF/DWARF parsing library used by `mozi.-a2l`.

## Rust API

```rust
let parser = mozi_elf::ElfParser::load("firmware.elf")?;
let result = mozi_elf::pipeline::extract_importable_symbols(&parser);
```

The import pipeline combines:

- ELF symbol table extraction through `object`
- data-like section filtering for `.rodata`, `.data`, `.bss`, and custom data/BSS sections
- DWARF type recovery through `gimli`
- aggregate detection for structures, unions, and arrays
- zero-size symbol inference from section-relative symbol spacing

## Dynamic Library

Build the shared library:

```bash
cargo build --manifest-path crates/mozi-elf/Cargo.toml --release
```

Linux output:

```text
crates/mozi-elf/target/release/libmozi_elf.so
```

The C ABI exports:

- `mozi_elf_parse_file_json(const char *path) -> char *`
- `mozi_elf_free_string(char *value)`

`mozi_elf_parse_file_json` returns a JSON payload containing import stats, filtered symbols, section counts, and data-like sections.
