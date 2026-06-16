use super::asap2::{A2lDataType, A2lElement};
use super::types::axis::AxisPts;
use super::types::characteristic::{Characteristic, CharacteristicType};
use super::types::compu_method::CompuMethod;
use super::types::measurement::Measurement;
use crate::database::schema::SymbolRecord;

pub struct A2lBuilder {
    pub project_name: String,
    pub module_name: String,
    pub measurements: Vec<Measurement>,
    pub characteristics: Vec<Characteristic>,
    pub axis_pts: Vec<AxisPts>,
    pub compu_methods: Vec<CompuMethod>,
    pub record_layouts: Vec<RecordLayout>,
}

impl A2lBuilder {
    pub fn new(project_name: &str, module_name: &str) -> Self {
        A2lBuilder {
            project_name: project_name.to_string(),
            module_name: module_name.to_string(),
            measurements: Vec::new(),
            characteristics: Vec::new(),
            axis_pts: Vec::new(),
            compu_methods: Vec::new(),
            record_layouts: Vec::new(),
        }
    }

    pub fn add_measurement(&mut self, record: &SymbolRecord) -> Result<(), String> {
        let data_type = symbol_data_type(record)?;
        let matrix_dim = symbol_matrix_dim(record, &data_type);
        self.measurements.push(Measurement {
            base: A2lElement {
                name: record.name.clone(),
                long_identifier: symbol_description(record),
                address: record.address,
                data_type: data_type.clone(),
                conversion_method: conversion_method(record),
            },
            resolution: 1,
            accuracy: 0.0,
            lower_limit: lower_limit(record, &data_type),
            upper_limit: upper_limit(record, &data_type),
            read_write: false,
            bit_mask: None,
            matrix_dim,
            data_type,
            address: record.address,
        });
        Ok(())
    }

    pub fn add_characteristic(&mut self, record: &SymbolRecord) -> Result<(), String> {
        let data_type = symbol_data_type(record)?;
        let matrix_dim = symbol_matrix_dim(record, &data_type);
        self.characteristics.push(Characteristic {
            base: A2lElement {
                name: record.name.clone(),
                long_identifier: symbol_description(record),
                address: record.address,
                data_type: data_type.clone(),
                conversion_method: conversion_method(record),
            },
            characteristic_type: characteristic_type(record, matrix_dim.as_deref()),
            address: record.address,
            deposit: record_layout_name(&data_type, matrix_dim.as_deref(), false),
            max_diff: 0.0,
            lower_limit: lower_limit(record, &data_type),
            upper_limit: upper_limit(record, &data_type),
            matrix_dim,
            axis_refs: None,
        });
        Ok(())
    }

    pub fn add_axis_pts(&mut self, record: &SymbolRecord) -> Result<(), String> {
        let data_type = symbol_data_type(record)?;
        let matrix_dim = symbol_matrix_dim(record, &data_type);
        let max_axis_points = record
            .array_dimensions
            .as_ref()
            .or(matrix_dim.as_ref())
            .and_then(|dimensions| dimensions.first().copied())
            .unwrap_or(1) as u32;

        self.axis_pts.push(AxisPts {
            base: A2lElement {
                name: record.name.clone(),
                long_identifier: symbol_description(record),
                address: record.address,
                data_type: data_type.clone(),
                conversion_method: conversion_method(record),
            },
            input_quantity: "NO_INPUT_QUANTITY".to_string(),
            deposit: record_layout_name(&data_type, matrix_dim.as_deref(), true),
            max_axis_points,
            lower_limit: lower_limit(record, &data_type),
            upper_limit: upper_limit(record, &data_type),
            data_type,
            matrix_dim,
            address: record.address,
        });
        Ok(())
    }

    pub fn build(&self) -> String {
        super::writer::A2lWriter::write(self)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordLayout {
    pub name: String,
    pub entries: Vec<RecordLayoutEntry>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordLayoutEntry {
    pub name: String,
    pub offset: i64,
    pub data_type: A2lDataType,
}

fn symbol_data_type(record: &SymbolRecord) -> Result<A2lDataType, String> {
    let element_size = symbol_element_size(record);
    if let Some(data_type) = A2lDataType::from_c_type(&record.type_name, element_size) {
        return Ok(data_type);
    }

    match element_size {
        1 => Ok(A2lDataType::Ubyte),
        2 => Ok(A2lDataType::Uword),
        4 if record.type_name.to_lowercase().contains("float") => Ok(A2lDataType::Float32Ieee),
        4 => Ok(A2lDataType::Ulong),
        8 if record.type_name.to_lowercase().contains("double") => Ok(A2lDataType::Float64Ieee),
        8 => Ok(A2lDataType::AUint64),
        size if size > 0 => Ok(A2lDataType::Ubyte),
        _ => Err(format!(
            "Unknown type for {}: {} ({} bytes)",
            record.name, record.type_name, element_size
        )),
    }
}

fn symbol_description(record: &SymbolRecord) -> String {
    if record.type_name.is_empty() {
        "-".to_string()
    } else {
        format!("{} ({})", record.name, record.type_name)
    }
}

fn conversion_method(record: &SymbolRecord) -> String {
    record
        .conversion_method
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "NO_COMPU_METHOD".to_string())
}

fn characteristic_type(_record: &SymbolRecord, matrix_dim: Option<&[usize]>) -> CharacteristicType {
    if matrix_dim.is_some() {
        return CharacteristicType::ValBlk;
    }

    CharacteristicType::Value
}

fn symbol_matrix_dim(record: &SymbolRecord, data_type: &A2lDataType) -> Option<Vec<usize>> {
    if let Some(dimensions) = &record.array_dimensions {
        return Some(dimensions.clone());
    }

    if !symbol_type_is_unknown(record) {
        return None;
    }

    let element_size = data_type.byte_size();
    if element_size == 0 || record.size <= element_size {
        return None;
    }

    let element_count = record.size / element_size;
    if element_count > 1 {
        Some(vec![element_count as usize])
    } else {
        None
    }
}

fn symbol_type_is_unknown_name(type_name: &str) -> bool {
    let lower = type_name.trim().to_ascii_lowercase();
    lower.is_empty()
        || matches!(lower.as_str(), "unknown" | "data" | "object")
        || lower.starts_with("struct ")
        || lower.ends_with("_t")
        || lower.contains("list_t")
}

fn symbol_type_is_unknown(record: &SymbolRecord) -> bool {
    record.is_aggregate || symbol_type_is_unknown_name(&record.type_name)
}

fn lower_limit(record: &SymbolRecord, data_type: &A2lDataType) -> f64 {
    record
        .lower_limit
        .unwrap_or_else(|| default_limits(data_type).0)
}

fn upper_limit(record: &SymbolRecord, data_type: &A2lDataType) -> f64 {
    record
        .upper_limit
        .unwrap_or_else(|| default_limits(data_type).1)
}

fn default_limits(data_type: &A2lDataType) -> (f64, f64) {
    match data_type {
        A2lDataType::Sbyte => (-128.0, 127.0),
        A2lDataType::Sword => (-32768.0, 32767.0),
        A2lDataType::Slong => (-2147483648.0, 2147483647.0),
        A2lDataType::AInt64 => (i64::MIN as f64, i64::MAX as f64),
        A2lDataType::Ubyte => (0.0, 255.0),
        A2lDataType::Uword => (0.0, 65535.0),
        A2lDataType::Ulong => (0.0, 4294967295.0),
        A2lDataType::AUint64 => (0.0, u64::MAX as f64),
        A2lDataType::Float32Ieee => (-3.4e38, 3.4e38),
        A2lDataType::Float64Ieee => (-1.7e308, 1.7e308),
    }
}

fn record_layout_name(
    data_type: &A2lDataType,
    dimensions: Option<&[usize]>,
    is_axis: bool,
) -> String {
    let prefix = match dimensions.map(|items| items.len()).unwrap_or(0) {
        0 => {
            if is_axis {
                "Lookup1D_X"
            } else {
                "Scalar"
            }
        }
        1 => {
            if is_axis {
                "Lookup1D_X"
            } else {
                "Lookup1D"
            }
        }
        _ => {
            if is_axis {
                "Lookup2D_X"
            } else {
                "Lookup2D"
            }
        }
    };
    format!("{prefix}_{}", layout_type_name(data_type))
}

fn layout_type_name(data_type: &A2lDataType) -> &'static str {
    match data_type {
        A2lDataType::Ubyte => "UBYTE",
        A2lDataType::Uword => "UWORD",
        A2lDataType::Ulong => "ULONG",
        A2lDataType::Sbyte => "SBYTE",
        A2lDataType::Sword => "SWORD",
        A2lDataType::Slong => "SLONG",
        A2lDataType::AInt64 => "A_INT64",
        A2lDataType::AUint64 => "A_UINT64",
        A2lDataType::Float32Ieee => "FLOAT32_IEEE",
        A2lDataType::Float64Ieee => "FLOAT64_IEEE",
    }
}

fn symbol_element_size(record: &SymbolRecord) -> u64 {
    let Some(dimensions) = &record.array_dimensions else {
        return record.size;
    };
    let element_count = dimensions.iter().copied().product::<usize>() as u64;
    if element_count == 0 {
        record.size
    } else {
        record.size / element_count
    }
}
