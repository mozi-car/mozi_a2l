use object::{File, Object, ObjectSection, ObjectSymbol};

/// ELF 符号表条目
#[derive(Debug, Clone, serde::Serialize)]
pub struct SymbolEntry {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub binding: String,
    pub sym_type: String,
    pub type_name: String,
    pub section: String,
    pub is_array: bool,
    pub is_aggregate: bool,
    pub array_dimensions: Option<Vec<usize>>,
}

/// 从 ELF 符号表提取所有符号
pub fn extract_symbols(file: &File) -> Vec<SymbolEntry> {
    let mut symbols = Vec::new();
    for symbol in file.symbols() {
        let name = match symbol.name() {
            Ok(n) if !n.is_empty() => n.to_string(),
            _ => continue,
        };
        let address = symbol.address();
        let size = symbol.size();
        let kind = symbol.kind();
        if matches!(kind, object::SymbolKind::File | object::SymbolKind::Section) {
            continue;
        }
        let sym_type = format!("{kind:?}");
        let binding = if kind == object::SymbolKind::File {
            "FILE".to_string()
        } else if kind == object::SymbolKind::Section {
            "SECTION".to_string()
        } else {
            // Default: use binding from raw symbol if available, else "GLOBAL"
            "GLOBAL".to_string()
        };
        let section = symbol
            .section()
            .index()
            .and_then(|idx| file.section_by_index(idx).ok())
            .and_then(|s| s.name().ok())
            .unwrap_or("")
            .to_string();
        symbols.push(SymbolEntry {
            name,
            address,
            size,
            binding,
            sym_type,
            type_name: String::new(),
            section,
            is_array: false,
            is_aggregate: false,
            array_dimensions: None,
        });
    }
    symbols
}
