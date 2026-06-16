use mozi_elf::parser::ElfParser;
use mozi_elf::parser::SymbolEntry;
use mozi_elf::symbols::extract_symbols;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct ElfState {
    pub parser: Mutex<Option<ElfParser>>,
}

/// Load an ELF file from the given path and store it in the ELF state.
pub fn load_elf(path: PathBuf, state: &mut ElfState) -> Result<String, String> {
    let parser = ElfParser::load(&path).map_err(|e| e.to_string())?;
    let mut guard = state.parser.lock().unwrap();
    *guard = Some(parser);
    Ok(format!("Loaded ELF: {}", path.display()))
}

/// Extract symbols from the currently loaded ELF file.
pub fn get_symbols(state: &ElfState) -> Result<Vec<SymbolEntry>, String> {
    let guard = state.parser.lock().unwrap();
    match guard.as_ref() {
        Some(parser) => Ok(extract_symbols(&parser.file)),
        None => Err("No ELF file loaded".to_string()),
    }
}

// Re-export key types for downstream consumers
// Re-exports are in mod.rs to avoid duplicate import
