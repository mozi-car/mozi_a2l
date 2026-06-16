use super::schema::{A2lElementType, SymbolRecord};
use super::store::DbState;

/// Return all symbols, optionally filtered by a case-insensitive name substring.
/// Results are sorted by address.
pub fn query_symbols(
    name_filter: Option<String>,
    state: &DbState,
) -> Result<Vec<SymbolRecord>, String> {
    let symbols = state.symbols.lock().unwrap();
    let mut result: Vec<SymbolRecord> = symbols.values().cloned().collect();
    if let Some(filter) = name_filter {
        let filter_lower = filter.to_lowercase();
        result.retain(|s| s.name.to_lowercase().contains(&filter_lower));
    }
    result.sort_by_key(|s| s.address);
    Ok(result)
}

/// Mark a symbol as selected and assign an A2L element type.
pub fn select_symbol(id: i64, element_type: A2lElementType, state: &DbState) -> Result<(), String> {
    let mut symbols = state.symbols.lock().unwrap();
    if let Some(record) = symbols.get_mut(&id) {
        record.selected = true;
        record.a2l_element_type = Some(element_type);
        Ok(())
    } else {
        Err(format!("Symbol id {} not found", id))
    }
}

/// Deselect a symbol, clearing its A2L element type assignment.
pub fn deselect_symbol(id: i64, state: &DbState) -> Result<(), String> {
    let mut symbols = state.symbols.lock().unwrap();
    if let Some(record) = symbols.get_mut(&id) {
        record.selected = false;
        record.a2l_element_type = None;
        Ok(())
    } else {
        Err(format!("Symbol id {} not found", id))
    }
}

/// Return all selected symbols, sorted by section then address.
pub fn get_selected(state: &DbState) -> Result<Vec<SymbolRecord>, String> {
    let symbols = state.symbols.lock().unwrap();
    let mut result: Vec<SymbolRecord> = symbols.values().filter(|s| s.selected).cloned().collect();
    result.sort_by_key(|s| (s.section.clone(), s.address));
    Ok(result)
}

pub fn clear_database(state: &DbState) {
    let mut symbols = state.symbols.lock().unwrap();
    symbols.clear();
    let mut next_id = state.next_id.lock().unwrap();
    *next_id = 0;
}
