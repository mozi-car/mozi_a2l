use std::collections::HashMap;
use std::sync::Mutex;

use super::schema::SymbolRecord;

pub struct DbState {
    pub symbols: Mutex<HashMap<i64, SymbolRecord>>,
    pub next_id: Mutex<i64>,
}

impl Default for DbState {
    fn default() -> Self {
        Self {
            symbols: Mutex::new(HashMap::new()),
            next_id: Mutex::new(0),
        }
    }
}

/// Import raw ELF symbol entries into the database store.
pub fn import_symbols(state: &DbState, symbols: Vec<mozi_elf::parser::SymbolEntry>) {
    let mut store = state.symbols.lock().unwrap();
    let mut next_id = state.next_id.lock().unwrap();
    for sym in symbols {
        let id = *next_id;
        *next_id += 1;
        store.insert(
            id,
            SymbolRecord {
                id,
                name: sym.name,
                address: sym.address,
                size: sym.size,
                type_name: if sym.type_name.is_empty() {
                    sym.sym_type.clone()
                } else {
                    sym.type_name
                },
                section: sym.section,
                selected: false,
                a2l_element_type: None,
                is_array: sym.is_array,
                is_aggregate: sym.is_aggregate,
                array_dimensions: sym.array_dimensions,
                conversion_method: None,
                lower_limit: None,
                upper_limit: None,
            },
        );
    }
}
