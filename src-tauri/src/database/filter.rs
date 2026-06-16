use super::schema::SymbolRecord;

pub fn filter_by_name<'a>(symbols: &'a [SymbolRecord], query: &str) -> Vec<&'a SymbolRecord> {
    symbols
        .iter()
        .filter(|s| s.name.to_lowercase().contains(&query.to_lowercase()))
        .collect()
}

pub fn filter_by_address_range<'a>(
    symbols: &'a [SymbolRecord],
    start: u64,
    end: u64,
) -> Vec<&'a SymbolRecord> {
    symbols
        .iter()
        .filter(|s| s.address >= start && s.address <= end)
        .collect()
}

pub fn filter_by_section<'a>(symbols: &'a [SymbolRecord], section: &str) -> Vec<&'a SymbolRecord> {
    symbols.iter().filter(|s| s.section == section).collect()
}
