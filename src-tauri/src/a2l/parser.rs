//! A2L file parser.
//!
//! Parses existing `.a2l` files to support incremental update and address
//! synchronisation from ELF symbol tables.

use super::asap2::A2lDataType;
use super::types::a2l_project::A2lProject;
use super::types::a2l_type::{
    AxisPts, Characteristic, CompuMethod, ElementType, Measurement, RecordLayout,
};
use super::types::characteristic::CharacteristicType;

/// Errors that can occur while parsing A2L content.
#[derive(Debug, thiserror::Error)]
pub enum A2lParseError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid A2L format: {0}")]
    InvalidFormat(String),
}

/// Parse a complete A2L file content into an [A2lProject].
pub fn parse_a2l(content: &str) -> Result<A2lProject, A2lParseError> {
    if let Ok(project) = super::danielt::parse_project(content) {
        return Ok(project);
    }

    let mut project = A2lProject::new("parsed");
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        if line.is_empty() || line.starts_with("/*") || line.starts_with("//") {
            i += 1;
            continue;
        }

        if line.starts_with("ASAP2_VERSION") {
            // Consume the version header – already known.
            i += 1;
            continue;
        }

        if line.starts_with("/begin PROJECT") {
            i = parse_project(&lines, i, &mut project);
        } else if line.starts_with("/begin MEASUREMENT") {
            if let Some((elem, next)) = parse_measurement(&lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin CHARACTERISTIC") {
            if let Some((elem, next)) = parse_characteristic(&lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin AXIS_PTS") {
            if let Some((elem, next)) = parse_axis_pts(&lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin COMPU_METHOD") {
            if let Some((elem, next)) = parse_compu_method(&lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin RECORD_LAYOUT") {
            if let Some((elem, next)) = parse_record_layout(&lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    Ok(project)
}

// ---------------------------------------------------------------------------
// Internal block parsers
// ---------------------------------------------------------------------------

fn parse_project(lines: &[&str], mut i: usize, project: &mut A2lProject) -> usize {
    i += 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end PROJECT") {
            return i + 1;
        }

        if line.starts_with("/begin HEADER")
            || line.starts_with("  /begin HEADER")
            || line.starts_with("    /begin HEADER")
        {
            i = parse_header_block(lines, i);
        } else if line.starts_with("/begin MODULE") || line.starts_with("  /begin MODULE") {
            i = parse_module(lines, i, project);
        } else if line.starts_with("/begin MEASUREMENT") {
            if let Some((elem, next)) = parse_measurement(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin CHARACTERISTIC") {
            if let Some((elem, next)) = parse_characteristic(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin AXIS_PTS") {
            if let Some((elem, next)) = parse_axis_pts(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin COMPU_METHOD") {
            if let Some((elem, next)) = parse_compu_method(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin RECORD_LAYOUT") {
            if let Some((elem, next)) = parse_record_layout(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    i
}

fn parse_module(lines: &[&str], mut i: usize, project: &mut A2lProject) -> usize {
    i += 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end MODULE") {
            return i + 1;
        }

        if line.starts_with("/begin MEASUREMENT") {
            if let Some((elem, next)) = parse_measurement(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin CHARACTERISTIC") {
            if let Some((elem, next)) = parse_characteristic(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin AXIS_PTS") {
            if let Some((elem, next)) = parse_axis_pts(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin COMPU_METHOD") {
            if let Some((elem, next)) = parse_compu_method(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else if line.starts_with("/begin RECORD_LAYOUT") {
            if let Some((elem, next)) = parse_record_layout(lines, i) {
                project.add_element(elem);
                i = next;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    i
}

fn parse_header_block(lines: &[&str], mut i: usize) -> usize {
    i += 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end HEADER") {
            return i + 1;
        }
        i += 1;
    }
    i
}

// ---------------------------------------------------------------------------
// MEASUREMENT
// ---------------------------------------------------------------------------

struct MeasurementFields {
    name: String,
    description: String,
    data_type: A2lDataType,
    address: u64,
    conversion_method: String,
    resolution: i32,
    accuracy: f64,
    lower_limit: f64,
    upper_limit: f64,
    read_write: bool,
}

fn parse_measurement(lines: &[&str], start: usize) -> Option<(ElementType, usize)> {
    // Extract name from the "/begin MEASUREMENT <name>" line.
    let open_line = lines[start].trim();
    let open_parts: Vec<&str> = open_line.split_whitespace().collect();
    let name_from_open = if open_parts.len() > 2 {
        open_parts[2..].join(" ")
    } else {
        String::new()
    };

    let mut f = MeasurementFields {
        name: name_from_open,
        description: String::new(),
        data_type: A2lDataType::Ulong,
        address: 0,
        conversion_method: String::new(),
        resolution: 0,
        accuracy: 0.0,
        lower_limit: 0.0,
        upper_limit: 0.0,
        read_write: false,
    };

    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end MEASUREMENT") {
            return Some((
                ElementType::Measurement(Measurement::new(&f.name, f.address, f.data_type)),
                i + 1,
            ));
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(&first) = parts.first() {
            match first {
                "Name" | "IDENT" => {
                    if parts.len() > 1 {
                        f.name = parts[1..].join(" ");
                    }
                }
                "LongIdentifier" | "LONG_IDENT" => {
                    if parts.len() > 1 {
                        f.description = parts[1..].join(" ");
                    }
                }
                "DATATYPE" => {
                    f.data_type = parse_a2l_data_type(line);
                }
                "ECU_ADDRESS" | "ADDRESS" => {
                    if parts.len() > 1 {
                        f.address =
                            u64::from_str_radix(parts[1].trim_start_matches("0x"), 16).unwrap_or(0);
                    }
                }
                "CONVERSION" => {
                    if parts.len() > 1 {
                        f.conversion_method = parts[1..].join(" ");
                    }
                }
                "RESOLUTION" => {
                    if parts.len() > 1 {
                        f.resolution = parts[1].parse().unwrap_or(0);
                    }
                }
                "ACCURACY" => {
                    if parts.len() > 1 {
                        f.accuracy = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "LOWER_LIMIT" => {
                    if parts.len() > 1 {
                        f.lower_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "UPPER_LIMIT" => {
                    if parts.len() > 1 {
                        f.upper_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "READ_WRITE" => {
                    f.read_write = true;
                }
                _ => {}
            }
        }

        i += 1;
    }

    None
}

// ---------------------------------------------------------------------------
// CHARACTERISTIC
// ---------------------------------------------------------------------------

fn parse_characteristic(lines: &[&str], start: usize) -> Option<(ElementType, usize)> {
    let mut name = extract_name_from_begin(lines[start], "CHARACTERISTIC");
    let mut description = String::new();
    let mut char_type = CharacteristicType::Value;
    let mut address = 0u64;
    let mut deposit = String::new();
    let mut conversion_method = String::new();
    let mut lower_limit = 0.0f64;
    let mut upper_limit = 0.0f64;
    let mut max_diff = 0.0f64;
    let mut data_type = A2lDataType::Ulong;

    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end CHARACTERISTIC") {
            let mut ch = Characteristic::new(&name, address, data_type);
            ch.base.long_identifier = description;
            ch.characteristic_type = char_type;
            ch.deposit = deposit;
            ch.base.conversion_method = conversion_method;
            ch.lower_limit = lower_limit;
            ch.upper_limit = upper_limit;
            ch.max_diff = max_diff;
            return Some((ElementType::Characteristic(ch), i + 1));
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(&first) = parts.first() {
            match first {
                "Name" => {
                    if parts.len() > 1 {
                        name = parts[1..].join(" ");
                    }
                }
                "LongIdentifier" => {
                    if parts.len() > 1 {
                        description = parts[1..].join(" ");
                    }
                }
                "VALUE" => char_type = CharacteristicType::Value,
                "CURVE" => char_type = CharacteristicType::Curve,
                "MAP" => char_type = CharacteristicType::Map,
                "VAL_BLK" => char_type = CharacteristicType::ValBlk,
                "ASCII" => char_type = CharacteristicType::ASCII,
                "ECU_ADDRESS" | "ADDRESS" => {
                    if parts.len() > 1 {
                        address =
                            u64::from_str_radix(parts[1].trim_start_matches("0x"), 16).unwrap_or(0);
                    }
                }
                "DEPOSIT" => {
                    if parts.len() > 1 {
                        deposit = parts[1..].join(" ");
                    }
                }
                "CONVERSION" => {
                    if parts.len() > 1 {
                        conversion_method = parts[1..].join(" ");
                    }
                }
                "LOWER_LIMIT" => {
                    if parts.len() > 1 {
                        lower_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "UPPER_LIMIT" => {
                    if parts.len() > 1 {
                        upper_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "MAX_DIFF" => {
                    if parts.len() > 1 {
                        max_diff = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "DATATYPE" => {
                    data_type = parse_a2l_data_type(line);
                }
                _ => {}
            }
        }

        i += 1;
    }

    None
}

// ---------------------------------------------------------------------------
// AXIS_PTS
// ---------------------------------------------------------------------------

fn parse_axis_pts(lines: &[&str], start: usize) -> Option<(ElementType, usize)> {
    let mut name = extract_name_from_begin(lines[start], "AXIS_PTS");
    let mut description = String::new();
    let mut address = 0u64;
    let mut input_quantity = String::new();
    let mut deposit = String::new();
    let mut conversion_method = String::new();
    let mut max_axis_points = 0u32;
    let mut lower_limit = 0.0f64;
    let mut upper_limit = 0.0f64;
    let mut data_type = A2lDataType::Ulong;

    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end AXIS_PTS") {
            let mut axis = AxisPts::new(&name, address, data_type.clone());
            axis.base.long_identifier = description;
            axis.input_quantity = input_quantity;
            axis.deposit = deposit;
            axis.base.conversion_method = conversion_method;
            axis.max_axis_points = max_axis_points;
            axis.lower_limit = lower_limit;
            axis.upper_limit = upper_limit;
            return Some((ElementType::AxisPts(axis), i + 1));
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(&first) = parts.first() {
            match first {
                "Name" => {
                    if parts.len() > 1 {
                        name = parts[1..].join(" ");
                    }
                }
                "LongIdentifier" => {
                    if parts.len() > 1 {
                        description = parts[1..].join(" ");
                    }
                }
                "ECU_ADDRESS" | "ADDRESS" => {
                    if parts.len() > 1 {
                        address =
                            u64::from_str_radix(parts[1].trim_start_matches("0x"), 16).unwrap_or(0);
                    }
                }
                "INPUT_QUANTITY" => {
                    if parts.len() > 1 {
                        input_quantity = parts[1..].join(" ");
                    }
                }
                "DEPOSIT" => {
                    if parts.len() > 1 {
                        deposit = parts[1..].join(" ");
                    }
                }
                "CONVERSION" => {
                    if parts.len() > 1 {
                        conversion_method = parts[1..].join(" ");
                    }
                }
                "MAX_AXIS_POINTS" => {
                    if parts.len() > 1 {
                        max_axis_points = parts[1].parse().unwrap_or(0);
                    }
                }
                "LOWER_LIMIT" => {
                    if parts.len() > 1 {
                        lower_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "UPPER_LIMIT" => {
                    if parts.len() > 1 {
                        upper_limit = parts[1].parse().unwrap_or(0.0);
                    }
                }
                "DATATYPE" => {
                    data_type = parse_a2l_data_type(line);
                }
                _ => {}
            }
        }

        i += 1;
    }

    None
}

// ---------------------------------------------------------------------------
// COMPU_METHOD
// ---------------------------------------------------------------------------

fn parse_compu_method(lines: &[&str], start: usize) -> Option<(ElementType, usize)> {
    let mut name = extract_name_from_begin(lines[start], "COMPU_METHOD");
    let mut _description = String::new();

    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end COMPU_METHOD") {
            return Some((ElementType::CompuMethod(CompuMethod::new(&name)), i + 1));
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(&first) = parts.first() {
            match first {
                "Name" => {
                    if parts.len() > 1 {
                        name = parts[1..].join(" ");
                    }
                }
                "LongIdentifier" => {
                    if parts.len() > 1 {
                        _description = parts[1..].join(" ");
                    }
                }
                _ => {}
            }
        }

        i += 1;
    }

    None
}

// ---------------------------------------------------------------------------
// RECORD_LAYOUT
// ---------------------------------------------------------------------------

fn parse_record_layout(lines: &[&str], start: usize) -> Option<(ElementType, usize)> {
    let mut name = extract_name_from_begin(lines[start], "RECORD_LAYOUT");

    let mut i = start + 1;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("/end RECORD_LAYOUT") {
            return Some((
                ElementType::RecordLayout(RecordLayout {
                    name,
                    entries: Vec::new(),
                }),
                i + 1,
            ));
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if let Some(&first) = parts.first() {
            if first == "Name" && parts.len() > 1 {
                name = parts[1..].join(" ");
            }
        }

        i += 1;
    }

    None
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn parse_a2l_data_type(line: &str) -> A2lDataType {
    let upper = line.to_ascii_uppercase();
    if upper.contains("FLOAT64") {
        A2lDataType::Float64Ieee
    } else if upper.contains("FLOAT32") {
        A2lDataType::Float32Ieee
    } else if upper.contains("A_INT64") {
        A2lDataType::AInt64
    } else if upper.contains("A_UINT64") {
        A2lDataType::AUint64
    } else if upper.contains("UBYTE") {
        A2lDataType::Ubyte
    } else if upper.contains("UWORD") {
        A2lDataType::Uword
    } else if upper.contains("ULONG") {
        A2lDataType::Ulong
    } else if upper.contains("SBYTE") {
        A2lDataType::Sbyte
    } else if upper.contains("SWORD") {
        A2lDataType::Sword
    } else if upper.contains("SLONG") {
        A2lDataType::Slong
    } else {
        A2lDataType::Ulong
    }
}

/// Extract the name from a `/begin BLOCKTYPE name` line.
/// Falls back to extracting from a `Name` keyword inside the block.
fn extract_name_from_begin(line: &str, block_type: &str) -> String {
    let trimmed = line.trim_start();
    let prefix = format!("/begin {}", block_type);
    if let Some(rest) = trimmed.strip_prefix(&prefix) {
        let name = rest.trim();
        if !name.is_empty() {
            return name.trim_matches('"').to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_input() {
        let result = parse_a2l("");
        assert!(result.is_ok());
        let project = result.unwrap();
        assert!(project.elements.is_empty());
    }

    #[test]
    fn test_parse_with_header_only() {
        let content = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE test_mod ""
    /end MODULE
/end PROJECT
"#;
        let result = parse_a2l(content);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_measurement() {
        let content = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE test_mod ""
        /begin MEASUREMENT sensor_voltage
            "Sensor voltage measurement"
            UWORD
            NO_COMPU_METHOD
            1
            0.0
            LOWER_LIMIT 0.0
            UPPER_LIMIT 5.0
            ECU_ADDRESS 0x00001000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
        let result = parse_a2l(content).unwrap();
        assert_eq!(result.elements.len(), 1);
        match &result.elements[0] {
            ElementType::Measurement(m) => {
                assert_eq!(m.base.name, "sensor_voltage");
                assert_eq!(m.base.address, 0x1000);
            }
            _ => panic!("Expected Measurement"),
        }
    }
}
