use std::borrow::Cow;
use std::collections::HashMap;

use gimli::{
    AttributeValue, DebuggingInformationEntry, Dwarf, EndianSlice, Expression, Operation,
    RunTimeEndian, SectionId, Unit, UnitOffset,
};
use object::{Object, ObjectSection};

use super::parser::ElfParser;

#[derive(Debug, Clone, serde::Serialize)]
pub struct VariableInfo {
    pub name: String,
    pub address: u64,
    pub type_name: String,
    pub size: u64,
    pub is_array: bool,
    pub is_aggregate: bool,
    pub array_dimensions: Option<Vec<usize>>,
    pub section: String,
}

#[derive(Debug, Clone, serde::Serialize)]
struct TypeInfo {
    name: String,
    size: u64,
    is_array: bool,
    is_aggregate: bool,
    array_dimensions: Option<Vec<usize>>,
}

type DwarfReader<'a> = EndianSlice<'a, RunTimeEndian>;

/// Extract global/static variables and their C-like type metadata from DWARF.
pub fn extract_variables(parser: &ElfParser) -> Vec<VariableInfo> {
    match extract_variables_result(parser) {
        Ok(variables) => variables,
        Err(error) => {
            if std::env::var_os("MOZI_DWARF_DEBUG").is_some() {
                eprintln!("MOZI_DWARF_DEBUG: failed to extract DWARF variables: {error}");
            }
            Vec::new()
        }
    }
}

pub fn variable_type_maps(
    parser: &ElfParser,
) -> (HashMap<String, VariableInfo>, HashMap<u64, VariableInfo>) {
    let mut by_name = HashMap::new();
    let mut by_address = HashMap::new();

    for variable in extract_variables(parser) {
        by_address.insert(variable.address, variable.clone());
        by_name.insert(variable.name.clone(), variable);
    }

    (by_name, by_address)
}

fn extract_variables_result(parser: &ElfParser) -> Result<Vec<VariableInfo>, gimli::Error> {
    let endian = if parser.file.is_little_endian() {
        RunTimeEndian::Little
    } else {
        RunTimeEndian::Big
    };

    let load_section = |id: SectionId| -> Result<DwarfReader<'_>, gimli::Error> {
        let data = parser
            .file
            .section_by_name(id.name())
            .and_then(|section| section.uncompressed_data().ok())
            .unwrap_or(Cow::Borrowed(&[]));
        let data = match data {
            Cow::Borrowed(data) => data,
            Cow::Owned(data) => Box::leak(data.into_boxed_slice()),
        };
        Ok(EndianSlice::new(data, endian))
    };

    let dwarf = Dwarf::load(load_section)?;
    let mut variables = Vec::new();
    let mut variable_entries = 0usize;
    let mut named_variables = 0usize;
    let mut addressed_variables = 0usize;
    let mut typed_variables = 0usize;
    let mut units = dwarf.units();

    while let Some(header) = units.next()? {
        let unit = dwarf.unit(header)?;
        let mut entries = unit.entries();

        while let Some(entry) = entries.next_dfs()? {
            if entry.tag() != gimli::DW_TAG_variable {
                continue;
            }
            variable_entries += 1;

            let Some(name) = entry_name(&dwarf, &unit, entry)? else {
                continue;
            };
            named_variables += 1;
            let Some(address) = entry_address(&unit, entry)? else {
                continue;
            };
            addressed_variables += 1;
            let Some(type_offset) = entry_type_offset(&unit, entry)? else {
                continue;
            };
            typed_variables += 1;

            let type_info = resolve_type(&dwarf, &unit, type_offset)?;
            variables.push(VariableInfo {
                name,
                address,
                type_name: type_info.name,
                size: type_info.size,
                is_array: type_info.is_array,
                is_aggregate: type_info.is_aggregate,
                array_dimensions: type_info.array_dimensions,
                section: section_name_for_address(parser, address),
            });
        }
    }

    if std::env::var_os("MOZI_DWARF_DEBUG").is_some() {
        eprintln!(
            "MOZI_DWARF_DEBUG: variable_entries={variable_entries}, named={named_variables}, addressed={addressed_variables}, typed={typed_variables}, extracted={}",
            variables.len()
        );
    }

    Ok(variables)
}

fn entry_name(
    dwarf: &Dwarf<DwarfReader<'_>>,
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<Option<String>, gimli::Error> {
    let Some(attr) = entry.attr(gimli::DW_AT_name) else {
        return Ok(None);
    };

    match attr.value() {
        AttributeValue::DebugStrRef(offset) => {
            let name = dwarf.string(offset)?.to_string_lossy().into_owned();
            Ok(Some(name))
        }
        AttributeValue::String(value) => Ok(Some(value.to_string_lossy().into_owned())),
        AttributeValue::DebugLineStrRef(offset) => {
            let name = dwarf.line_string(offset)?.to_string_lossy().into_owned();
            Ok(Some(name))
        }
        AttributeValue::DebugStrOffsetsIndex(index) => {
            let offset = dwarf.string_offset(unit, index)?;
            let name = dwarf.string(offset)?.to_string_lossy().into_owned();
            Ok(Some(name))
        }
        _ => Ok(None),
    }
}

fn entry_address(
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<Option<u64>, gimli::Error> {
    let Some(attr) = entry.attr(gimli::DW_AT_location) else {
        return Ok(None);
    };

    let expr = match attr.value() {
        AttributeValue::Exprloc(expr) => expr,
        AttributeValue::Block(block) => Expression(block),
        AttributeValue::Addr(address) => return Ok(Some(address)),
        _ => return Ok(None),
    };

    let mut operations = expr.operations(unit.encoding());
    while let Some(operation) = operations.next()? {
        if let Operation::Address { address } = operation {
            return Ok(Some(address));
        }
    }

    Ok(None)
}

fn entry_type_offset(
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<Option<UnitOffset>, gimli::Error> {
    let Some(attr) = entry.attr(gimli::DW_AT_type) else {
        return Ok(None);
    };

    match attr.value() {
        AttributeValue::UnitRef(offset) => Ok(Some(offset)),
        AttributeValue::DebugInfoRef(offset) => Ok(offset.to_unit_offset(&unit.header)),
        _ => Ok(None),
    }
}

fn resolve_type(
    dwarf: &Dwarf<DwarfReader<'_>>,
    unit: &Unit<DwarfReader<'_>>,
    offset: UnitOffset,
) -> Result<TypeInfo, gimli::Error> {
    let entry = unit.entry(offset)?;

    match entry.tag() {
        gimli::DW_TAG_base_type => resolve_base_type(dwarf, unit, &entry),
        gimli::DW_TAG_typedef => {
            if let Some(type_offset) = entry_type_offset(unit, &entry)? {
                let mut inner = resolve_type(dwarf, unit, type_offset)?;
                if let Some(name) = entry_name(dwarf, unit, &entry)? {
                    inner.name = name;
                }
                Ok(inner)
            } else {
                Ok(named_type_or_unknown(dwarf, unit, &entry, "typedef"))
            }
        }
        gimli::DW_TAG_const_type
        | gimli::DW_TAG_volatile_type
        | gimli::DW_TAG_restrict_type
        | gimli::DW_TAG_atomic_type => {
            if let Some(type_offset) = entry_type_offset(unit, &entry)? {
                resolve_type(dwarf, unit, type_offset)
            } else {
                Ok(TypeInfo {
                    name: "void".to_string(),
                    size: 0,
                    is_array: false,
                    is_aggregate: false,
                    array_dimensions: None,
                })
            }
        }
        gimli::DW_TAG_array_type => resolve_array_type(dwarf, unit, &entry),
        gimli::DW_TAG_pointer_type => {
            let size = entry_byte_size(&entry)?.unwrap_or(unit.encoding().address_size as u64);
            Ok(TypeInfo {
                name: "pointer".to_string(),
                size,
                is_array: false,
                is_aggregate: false,
                array_dimensions: None,
            })
        }
        gimli::DW_TAG_structure_type => Ok(named_type_or_unknown(dwarf, unit, &entry, "struct")),
        gimli::DW_TAG_union_type => Ok(named_type_or_unknown(dwarf, unit, &entry, "union")),
        gimli::DW_TAG_enumeration_type => {
            let size = entry_byte_size(&entry)?.unwrap_or(4);
            Ok(TypeInfo {
                name: "enum".to_string(),
                size,
                is_array: false,
                is_aggregate: false,
                array_dimensions: None,
            })
        }
        _ => Ok(named_type_or_unknown(dwarf, unit, &entry, "unknown")),
    }
}

fn resolve_base_type(
    dwarf: &Dwarf<DwarfReader<'_>>,
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<TypeInfo, gimli::Error> {
    let size = entry_byte_size(entry)?.unwrap_or(0);
    let name =
        entry_name(dwarf, unit, entry)?.unwrap_or_else(|| base_type_name(entry, size).to_string());

    Ok(TypeInfo {
        name,
        size,
        is_array: false,
        is_aggregate: false,
        array_dimensions: None,
    })
}

fn resolve_array_type(
    dwarf: &Dwarf<DwarfReader<'_>>,
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<TypeInfo, gimli::Error> {
    let element_type = if let Some(type_offset) = entry_type_offset(unit, entry)? {
        resolve_type(dwarf, unit, type_offset)?
    } else {
        TypeInfo {
            name: "unknown".to_string(),
            size: 0,
            is_array: false,
            is_aggregate: false,
            array_dimensions: None,
        }
    };

    let mut dimensions = Vec::new();
    let mut tree = unit.entries_tree(Some(entry.offset()))?;
    let root = tree.root()?;
    let mut children = root.children();

    while let Some(child) = children.next()? {
        let child_entry = child.entry();
        if child_entry.tag() != gimli::DW_TAG_subrange_type {
            continue;
        }
        if let Some(count) = subrange_count(child_entry)? {
            dimensions.push(count);
        }
    }

    let element_count = dimensions.iter().copied().product::<usize>().max(1) as u64;
    Ok(TypeInfo {
        name: element_type.name,
        size: element_type.size.saturating_mul(element_count),
        is_array: true,
        is_aggregate: true,
        array_dimensions: if dimensions.is_empty() {
            None
        } else {
            Some(dimensions)
        },
    })
}

fn subrange_count(
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<Option<usize>, gimli::Error> {
    if let Some(attr) = entry.attr(gimli::DW_AT_count) {
        return Ok(attr.udata_value().map(|value| value as usize));
    }

    if let Some(attr) = entry.attr(gimli::DW_AT_upper_bound) {
        return Ok(attr.udata_value().map(|value| value as usize + 1));
    }

    Ok(None)
}

fn entry_byte_size(
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
) -> Result<Option<u64>, gimli::Error> {
    Ok(entry
        .attr(gimli::DW_AT_byte_size)
        .and_then(|attr| attr.udata_value()))
}

fn base_type_name(
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
    size: u64,
) -> &'static str {
    match entry
        .attr(gimli::DW_AT_encoding)
        .and_then(|attr| attr.udata_value())
    {
        Some(value) if value == gimli::DW_ATE_float.0 as u64 && size == 4 => "float",
        Some(value) if value == gimli::DW_ATE_float.0 as u64 && size == 8 => "double",
        Some(value) if value == gimli::DW_ATE_signed.0 as u64 && size == 1 => "int8_t",
        Some(value) if value == gimli::DW_ATE_signed.0 as u64 && size == 2 => "int16_t",
        Some(value) if value == gimli::DW_ATE_signed.0 as u64 && size == 4 => "int32_t",
        Some(value) if value == gimli::DW_ATE_signed.0 as u64 && size == 8 => "int64_t",
        Some(value) if value == gimli::DW_ATE_unsigned.0 as u64 && size == 1 => "uint8_t",
        Some(value) if value == gimli::DW_ATE_unsigned.0 as u64 && size == 2 => "uint16_t",
        Some(value) if value == gimli::DW_ATE_unsigned.0 as u64 && size == 4 => "uint32_t",
        Some(value) if value == gimli::DW_ATE_unsigned.0 as u64 && size == 8 => "uint64_t",
        _ => "unknown",
    }
}

fn named_type_or_unknown(
    dwarf: &Dwarf<DwarfReader<'_>>,
    unit: &Unit<DwarfReader<'_>>,
    entry: &DebuggingInformationEntry<DwarfReader<'_>, usize>,
    prefix: &str,
) -> TypeInfo {
    let size = entry_byte_size(entry).ok().flatten().unwrap_or(0);
    let name = entry_name(dwarf, unit, entry)
        .ok()
        .flatten()
        .map(|name| format!("{prefix} {name}"))
        .unwrap_or_else(|| prefix.to_string());

    TypeInfo {
        name,
        size,
        is_array: false,
        is_aggregate: matches!(prefix, "struct" | "union"),
        array_dimensions: None,
    }
}

fn section_name_for_address(parser: &ElfParser, address: u64) -> String {
    parser
        .file
        .sections()
        .find(|section| {
            let start = section.address();
            let end = start.saturating_add(section.size());
            address >= start && address < end
        })
        .and_then(|section| section.name().ok())
        .unwrap_or("")
        .to_string()
}
