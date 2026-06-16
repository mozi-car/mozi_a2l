use std::collections::HashMap;

use object::{Object, ObjectSection, SectionKind};

use super::parser::{ElfParser, SymbolEntry};

#[derive(Clone, Debug, serde::Serialize)]
pub struct ElfImportStats {
    pub imported: usize,
    pub raw_symbols: usize,
    pub filtered_zero_address: usize,
    pub filtered_zero_size: usize,
    pub filtered_non_data_section: usize,
    pub dwarf_typed: usize,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ElfImportResult {
    pub symbols: Vec<SymbolEntry>,
    pub stats: ElfImportStats,
    pub section_counts: HashMap<String, usize>,
    pub data_like_sections: Vec<SectionRange>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SectionRange {
    pub name: String,
    pub start: u64,
    pub end: u64,
    pub is_data_like: bool,
}

pub fn extract_importable_symbols(parser: &ElfParser) -> ElfImportResult {
    let mut symbols = super::symbols::extract_symbols(&parser.file);
    let raw_symbols = symbols.len();
    let section_ranges = section_ranges(parser);
    let (variables_by_name, variables_by_address) = super::dwarf::variable_type_maps(parser);
    let mut typed_count = 0usize;

    for symbol in &mut symbols {
        if symbol.section.is_empty() {
            if let Some(section) = section_for_address(&section_ranges, symbol.address) {
                symbol.section = section.name.clone();
            }
        }

        let variable = variables_by_address
            .get(&symbol.address)
            .or_else(|| variables_by_name.get(&symbol.name));

        if let Some(variable) = variable {
            symbol.type_name = variable.type_name.clone();
            symbol.size = if variable.size > 0 && !variable.is_aggregate {
                variable.size
            } else {
                symbol.size
            };
            symbol.is_array = variable.is_array;
            symbol.is_aggregate = variable.is_aggregate;
            symbol.array_dimensions = variable.array_dimensions.clone();
            if symbol.section.is_empty() {
                symbol.section = variable.section.clone();
            }
            typed_count += 1;
        }
    }

    infer_zero_symbol_sizes(&mut symbols, &section_ranges);

    for symbol in &mut symbols {
        if symbol.size > 0 {
            continue;
        }

        let variable = variables_by_address
            .get(&symbol.address)
            .or_else(|| variables_by_name.get(&symbol.name));

        if let Some(variable) = variable {
            if variable.size > 0 {
                symbol.size = variable.size;
            }
        }
    }

    let mut filtered_zero_address = 0usize;
    let mut filtered_zero_size = 0usize;
    let mut filtered_non_data_section = 0usize;
    let mut section_counts: HashMap<String, usize> = HashMap::new();
    for symbol in &symbols {
        *section_counts.entry(symbol.section.clone()).or_insert(0) += 1;
    }

    symbols.retain(|symbol| {
        if symbol.address == 0 {
            filtered_zero_address += 1;
            return false;
        }
        if symbol.size == 0 {
            filtered_zero_size += 1;
            return false;
        }
        let data_like = section_for_address(&section_ranges, symbol.address)
            .map(|section| section.is_data_like)
            .unwrap_or_else(|| is_calibration_data_section(&symbol.section));
        if !data_like {
            filtered_non_data_section += 1;
            return false;
        }
        true
    });

    ElfImportResult {
        stats: ElfImportStats {
            imported: symbols.len(),
            raw_symbols,
            filtered_zero_address,
            filtered_zero_size,
            filtered_non_data_section,
            dwarf_typed: typed_count,
        },
        symbols,
        section_counts,
        data_like_sections: section_ranges
            .into_iter()
            .filter(|section| section.is_data_like)
            .collect(),
    }
}

pub fn format_top_sections(section_counts: HashMap<String, usize>) -> String {
    let mut sections = section_counts.into_iter().collect::<Vec<_>>();
    sections.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    sections
        .into_iter()
        .take(20)
        .map(|(section, count)| {
            format!(
                "{}={count}",
                if section.is_empty() {
                    "<empty>"
                } else {
                    &section
                }
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn format_data_like_sections(sections: &[SectionRange]) -> String {
    sections
        .iter()
        .map(|section| {
            format!(
                "{}@0x{:X}..0x{:X}",
                section.name, section.start, section.end
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn section_ranges(parser: &ElfParser) -> Vec<SectionRange> {
    let mut sections = parser
        .file
        .sections()
        .filter_map(|section| {
            let name = section.name().ok()?.to_string();
            let start = section.address();
            let size = section.size();
            if start == 0 || size == 0 {
                return None;
            }
            let kind = section.kind();
            Some(SectionRange {
                is_data_like: is_data_section_kind(kind) || is_calibration_data_section(&name),
                name,
                start,
                end: start.saturating_add(size),
            })
        })
        .collect::<Vec<_>>();
    sections.sort_by_key(|section| section.start);
    sections
}

fn is_data_section_kind(kind: SectionKind) -> bool {
    matches!(
        kind,
        SectionKind::Data
            | SectionKind::ReadOnlyData
            | SectionKind::ReadOnlyDataWithRel
            | SectionKind::ReadOnlyString
            | SectionKind::UninitializedData
            | SectionKind::Common
            | SectionKind::Tls
            | SectionKind::UninitializedTls
            | SectionKind::TlsVariables
    )
}

fn section_for_address(sections: &[SectionRange], address: u64) -> Option<&SectionRange> {
    if address == 0 {
        return None;
    }

    let index = sections.partition_point(|section| section.start <= address);
    if index == 0 {
        return None;
    }

    let section = &sections[index - 1];
    (address < section.end).then_some(section)
}

fn infer_zero_symbol_sizes(symbols: &mut [SymbolEntry], sections: &[SectionRange]) {
    let mut ordered = symbols
        .iter()
        .enumerate()
        .filter_map(|(index, symbol)| {
            if symbol.address == 0 {
                return None;
            }
            let section = section_for_address(sections, symbol.address)?;
            if !section.is_data_like {
                return None;
            }
            Some((index, section.start, section.end, symbol.address))
        })
        .collect::<Vec<_>>();

    ordered.sort_by(|left, right| {
        left.1
            .cmp(&right.1)
            .then_with(|| left.3.cmp(&right.3))
            .then_with(|| left.0.cmp(&right.0))
    });

    let mut next_addresses = vec![None; ordered.len()];
    let mut current_section_start = None;
    let mut next_distinct_address = None;
    let mut current_address = None;

    for position in (0..ordered.len()).rev() {
        let (_, section_start, _, address) = ordered[position];
        if current_section_start != Some(section_start) {
            current_section_start = Some(section_start);
            next_distinct_address = None;
            current_address = None;
        }

        if current_address != Some(address) {
            next_distinct_address = current_address;
            current_address = Some(address);
        }
        next_addresses[position] = next_distinct_address;
    }

    for position in 0..ordered.len() {
        let (symbol_index, _section_start, section_end, address) = ordered[position];
        if symbols[symbol_index].size != 0 {
            continue;
        }

        let inferred_end = next_addresses[position].unwrap_or(section_end);
        let inferred_size = inferred_end.saturating_sub(address);
        if inferred_size > 0 && inferred_size <= 4096 {
            symbols[symbol_index].size = inferred_size;
        }
    }
}

fn is_calibration_data_section(section: &str) -> bool {
    let section = section.trim().to_ascii_lowercase();
    if section.is_empty() {
        return false;
    }

    matches!(
        section.as_str(),
        ".rodata" | ".data" | ".bss" | ".srodata" | ".sdata" | ".sbss"
    ) || section.contains("rodata")
        || section.contains("data")
        || section.contains("bss")
        || section.contains("calib")
        || section.contains("calprm")
        || section.contains("calibration")
}
