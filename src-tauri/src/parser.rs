//! ELF and DWARF symbol parser.
//!
//! Provides two tiers of symbol extraction:
//! - **Tier 1** (default): Parse the ELF symbol table via the `object` crate.
//!   Fast, no DWARF dependency, gives address + size + type.
//! - **Tier 2** (optional, behind `dwarf` feature): Also parse DWARF debug info
//!   via the `gimli` crate to recover high-level type information.

use object::{Object, ObjectSection, ObjectSymbol, SymbolKind};
use std::collections::BTreeMap;
use std::path::Path;

use crate::types::{RwPermission, SymbolInfo, SymbolType, Value};

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Parse an ELF file and return a map of symbol-name -> `Value::Map`.
///
/// The map keys are: `"name"`, `"address"`, `"size"`, `"kind"`.
/// When the `dwarf` feature is enabled, additional keys `"type_name"`,
/// `"is_signed"`, `"array_len"` etc. are included.
pub fn parse_elf<P: AsRef<Path>>(path: P) -> Result<BTreeMap<String, Value>, ParseError> {
    let file = std::fs::File::open(&path)
        .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?;
    let mmap = unsafe {
        memmap2::Mmap::map(&file)
            .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?
    };
    let obj = object::File::parse(&*mmap)?;

    let mut symbols = BTreeMap::new();

    for sym in obj.symbols() {
        let name = match sym.name() {
            Ok(n) if !n.is_empty() => n.to_string(),
            _ => continue,
        };
        let address = sym.address();
        let size = sym.size();
        let kind = sym.kind();

        let kind_str = match kind {
            SymbolKind::Text => "function",
            SymbolKind::Data => "data",
            SymbolKind::Section => "section",
            SymbolKind::File => "file",
            SymbolKind::Label => "label",
            SymbolKind::Tls => "tls",
            _ => "unknown",
        };

        let mut map = BTreeMap::new();
        map.insert("name".to_string(), Value::String(name.clone()));
        map.insert("address".to_string(), Value::Int(address as i64));
        map.insert("size".to_string(), Value::Int(size as i64));
        map.insert("kind".to_string(), Value::String(kind_str.to_string()));

        symbols.insert(name, Value::Map(map));
    }

    Ok(symbols)
}

/// Parse an ELF file and return the raw `object::File` for advanced use.
pub fn parse_elf_file<P: AsRef<Path>>(path: P) -> Result<object::File<'static>, ParseError> {
    let file = std::fs::File::open(&path)
        .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?;
    let mmap = unsafe {
        memmap2::Mmap::map(&file)
            .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?
    };
    // SAFETY: The mmap is leaked to satisfy the 'static lifetime requirement.
    // This is intentional for simplicity; production code should use an arena.
    let leaked: &'static [u8] = Box::leak(Box::new(mmap));
    let obj = object::File::parse(leaked)?;
    Ok(obj)
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("I/O error reading {0}: {1}")]
    Io(String, #[source] std::io::Error),

    #[error("ELF parse error: {0}")]
    Object(#[from] object::Error),

    #[error("DWARF parse error: {0}")]
    Dwarf(String),
}

// ---------------------------------------------------------------------------
// ElfParser — loads an ELF file and provides symbol extraction
// ---------------------------------------------------------------------------

/// Owned ELF parser that holds a memory-mapped file and the parsed object.
pub struct ElfParser {
    pub file: object::File<'static>,
}

impl ElfParser {
    /// Load an ELF file from disk using `memmap2`.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, ParseError> {
        let file = std::fs::File::open(&path)
            .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?;
        let mmap = unsafe {
            memmap2::Mmap::map(&file)
                .map_err(|e| ParseError::Io(path.as_ref().display().to_string(), e))?
        };
        let leaked: &'static [u8] = Box::leak(Box::new(mmap));
        let obj = object::File::parse(leaked)?;
        Ok(ElfParser { file: obj })
    }
}

/// Extract all named symbols from a parsed ELF file.
pub fn extract_symbols(obj: &object::File) -> Vec<SymbolInfo> {
    let mut out = Vec::new();
    for sym in obj.symbols() {
        let name = match sym.name() {
            Ok(n) if !n.is_empty() => n.to_string(),
            _ => continue,
        };
        let address = sym.address();
        let size = sym.size();
        let sym_type = match sym.kind() {
            SymbolKind::Text => SymbolType::Func,
            SymbolKind::Data => SymbolType::Object,
            SymbolKind::Section => SymbolType::Section,
            SymbolKind::File => SymbolType::File,
            _ => SymbolType::Unknown,
        };
        let section = sym
            .section()
            .index()
            .map(|idx| {
                obj.sections()
                    .nth(idx.0)
                    .and_then(|s| s.name().ok())
                    .unwrap_or("?")
                    .to_string()
            })
            .unwrap_or_else(|| "?".to_string());
        let rw_permission = match sym.kind() {
            SymbolKind::Text => RwPermission::Execute,
            SymbolKind::Data => RwPermission::ReadWrite,
            _ => RwPermission::Unknown,
        };
        out.push(SymbolInfo {
            name,
            address,
            size,
            sym_type,
            section,
            rw_permission,
            dwarf_type: None,
        });
    }
    out
}
