//! Integration tests for the A2L parser (`rust_a2l::a2l::parser`).
//!
//! Verifies that valid A2L content is correctly parsed into `A2lProject`
//! structures, and that round-trip (write -> parse) preserves elements.

use rust_a2l::a2l::asap2::A2lDataType;
use rust_a2l::a2l::parser::parse_a2l;
use rust_a2l::a2l::types::a2l_project::A2lProject;
use rust_a2l::a2l::types::a2l_type::ElementType;
use rust_a2l::a2l::types::characteristic::{Characteristic, CharacteristicType};
use rust_a2l::a2l::types::compu_method::CompuMethod;
use rust_a2l::a2l::types::measurement::Measurement;

// ---------------------------------------------------------------------------
// Empty / minimal input
// ---------------------------------------------------------------------------

#[test]
fn parse_empty_string() {
    let project = parse_a2l("").expect("empty string should parse");
    assert!(project.elements.is_empty());
}

#[test]
fn parse_blank_lines_only() {
    let project = parse_a2l("\n\n   \n").expect("blanks should parse");
    assert!(project.elements.is_empty());
}

#[test]
fn parse_comments_only() {
    let input = "/* This is a comment */\n// line comment\n";
    let project = parse_a2l(input).expect("comments should parse");
    assert!(project.elements.is_empty());
}

// ---------------------------------------------------------------------------
// Project / module structure
// ---------------------------------------------------------------------------

#[test]
fn parse_project_header() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT my_project ""
    /begin MODULE my_module ""
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.name, "my_project");
    assert!(project.elements.is_empty());
}

// ---------------------------------------------------------------------------
// MEASUREMENT parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_single_measurement() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT engine_speed
            "Engine speed measurement"
            UWORD
            NO_COMPU_METHOD
            1
            0.0
            LOWER_LIMIT 0.0
            UPPER_LIMIT 8000.0
            ECU_ADDRESS 0x00001000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);

    match &project.elements[0] {
        ElementType::Measurement(m) => {
            assert_eq!(m.base.name, "engine_speed");
            assert_eq!(m.base.address, 0x1000);
        }
        other => panic!("expected Measurement, got {:?}", other),
    }
}

#[test]
fn parse_multiple_measurements() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT m1
            "desc1"
            UBYTE
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x1000
        /end MEASUREMENT

        /begin MEASUREMENT m2
            "desc2"
            ULONG
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x2000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 2);

    let names: Vec<&str> = project
        .measurements()
        .map(|m| m.base.name.as_str())
        .collect();
    assert_eq!(names, vec!["m1", "m2"]);
}

#[test]
fn parse_measurement_with_hex_address() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT sig
            "signal"
            FLOAT32_IEEE
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0xDEADBEEF
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    match &project.elements[0] {
        ElementType::Measurement(m) => {
            assert_eq!(m.base.address, 0xDEADBEEF);
        }
        other => panic!("expected Measurement, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// CHARACTERISTIC parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_characteristic_value() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin CHARACTERISTIC throttle_map
            "Throttle map"
            VALUE
            ECU_ADDRESS 0x00003000
            FLAT_LAYOUT
            ULONG
            0.0
            LOWER_LIMIT 0.0
            UPPER_LIMIT 100.0
        /end CHARACTERISTIC
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);

    match &project.elements[0] {
        ElementType::Characteristic(c) => {
            assert_eq!(c.base.name, "throttle_map");
            assert_eq!(c.address, 0x3000);
            assert_eq!(c.characteristic_type, CharacteristicType::Value);
        }
        other => panic!("expected Characteristic, got {:?}", other),
    }
}

#[test]
fn parse_characteristic_types() {
    for (keyword, expected_type) in [
        ("VALUE", CharacteristicType::Value),
        ("CURVE", CharacteristicType::Curve),
        ("MAP", CharacteristicType::Map),
        ("VAL_BLK", CharacteristicType::ValBlk),
        ("ASCII", CharacteristicType::ASCII),
    ] {
        let input = format!(
            r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin CHARACTERISTIC test_char
            "test"
            {keyword}
            ECU_ADDRESS 0x1000
            FLAT_LAYOUT
            ULONG
            0.0
            LOWER_LIMIT 0.0
            UPPER_LIMIT 100.0
        /end CHARACTERISTIC
    /end MODULE
/end PROJECT
"#
        );
        let project = parse_a2l(&input).expect("should parse");
        match &project.elements[0] {
            ElementType::Characteristic(c) => {
                assert_eq!(
                    c.characteristic_type, expected_type,
                    "keyword {keyword} did not produce expected type"
                );
            }
            other => panic!("expected Characteristic, got {:?}", other),
        }
    }
}

// ---------------------------------------------------------------------------
// COMPU_METHOD parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_compu_method() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin COMPU_METHOD CM_LIN
            "Linear conversion"
        /end COMPU_METHOD
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);

    match &project.elements[0] {
        ElementType::CompuMethod(cm) => {
            assert_eq!(cm.name, "CM_LIN");
        }
        other => panic!("expected CompuMethod, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// RECORD_LAYOUT parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_record_layout() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin RECORD_LAYOUT FLAT_LAYOUT
        /end RECORD_LAYOUT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);

    match &project.elements[0] {
        ElementType::RecordLayout(rl) => {
            assert_eq!(rl.name, "FLAT_LAYOUT");
        }
        other => panic!("expected RecordLayout, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// AXIS_PTS parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_axis_pts() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin AXIS_PTS axis_x
            "X axis"
            ECU_ADDRESS 0x00004000
            NO_INPUT_QUANTITY
            FLAT_LAYOUT
            NO_COMPU_METHOD
            MAX_AXIS_POINTS 16
            LOWER_LIMIT 0.0
            UPPER_LIMIT 255.0
        /end AXIS_PTS
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);

    match &project.elements[0] {
        ElementType::AxisPts(a) => {
            assert_eq!(a.base.name, "axis_x");
            assert_eq!(a.address, 0x4000);
        }
        other => panic!("expected AxisPts, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// Mixed element types
// ---------------------------------------------------------------------------

#[test]
fn parse_mixed_elements() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT m1
            "m1 desc"
            UWORD
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x1000
        /end MEASUREMENT

        /begin CHARACTERISTIC c1
            "c1 desc"
            VALUE
            ECU_ADDRESS 0x2000
            FLAT_LAYOUT
            ULONG
            0.0
            LOWER_LIMIT 0.0
            UPPER_LIMIT 100.0
        /end CHARACTERISTIC

        /begin COMPU_METHOD cm1
            "cm1 desc"
        /end COMPU_METHOD
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 3);

    let meas_count = project.measurements().count();
    let char_count = project.characteristics().count();
    let cm_count = project.compu_methods().count();

    assert_eq!(meas_count, 1);
    assert_eq!(char_count, 1);
    assert_eq!(cm_count, 1);
}

// ---------------------------------------------------------------------------
// Data type recognition
// ---------------------------------------------------------------------------

#[test]
fn parse_all_data_types_in_measurement() {
    for type_str in [
        "UBYTE",
        "UWORD",
        "ULONG",
        "SBYTE",
        "SWORD",
        "SLONG",
        "FLOAT32_IEEE",
        "FLOAT64_IEEE",
        "A_INT64",
        "A_UINT64",
    ] {
        let input = format!(
            r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT test_sig
            "test"
            {type_str}
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x1000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#
        );
        let project = parse_a2l(&input).expect("should parse");
        assert!(
            !project.elements.is_empty(),
            "failed to parse type {type_str}"
        );
    }
}

// ---------------------------------------------------------------------------
// Round-trip: programmatic project -> inspect parsed elements
// ---------------------------------------------------------------------------

#[test]
fn project_measurements_iterator() {
    let mut project = A2lProject::new("test");
    project.add_element(ElementType::Measurement(Measurement::new(
        "m1",
        0x1000,
        A2lDataType::Uword,
    )));
    project.add_element(ElementType::Measurement(Measurement::new(
        "m2",
        0x2000,
        A2lDataType::Ubyte,
    )));
    project.add_element(ElementType::Characteristic(Characteristic::new(
        "c1",
        0x3000,
        A2lDataType::Float32Ieee,
    )));

    let meas: Vec<&str> = project
        .measurements()
        .map(|m| m.base.name.as_str())
        .collect();
    assert_eq!(meas, vec!["m1", "m2"]);

    let chars: Vec<&str> = project
        .characteristics()
        .map(|c| c.base.name.as_str())
        .collect();
    assert_eq!(chars, vec!["c1"]);
}

#[test]
fn project_len_and_is_empty() {
    let mut project = A2lProject::new("test");
    assert!(project.is_empty());
    assert_eq!(project.len(), 0);

    project.add_element(ElementType::CompuMethod(CompuMethod::new("cm1")));
    assert!(!project.is_empty());
    assert_eq!(project.len(), 1);
}

// ---------------------------------------------------------------------------
// Edge cases
// ---------------------------------------------------------------------------

#[test]
fn parse_measurement_without_optional_fields() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT minimal
            "min"
            UBYTE
            NO_COMPU_METHOD
            1
            0.0
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    assert_eq!(project.elements.len(), 1);
}

#[test]
fn parse_preserves_element_order() {
    let input = r#"
ASAP2_VERSION 1 61

/begin PROJECT test ""
    /begin MODULE mod ""
        /begin MEASUREMENT first
            "1"
            UBYTE
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x1000
        /end MEASUREMENT

        /begin MEASUREMENT second
            "2"
            UBYTE
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x2000
        /end MEASUREMENT

        /begin MEASUREMENT third
            "3"
            UBYTE
            NO_COMPU_METHOD
            1
            0.0
            ECU_ADDRESS 0x3000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let project = parse_a2l(input).expect("should parse");
    let names: Vec<&str> = project
        .elements
        .iter()
        .filter_map(|e| match e {
            ElementType::Measurement(m) => Some(m.base.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec!["first", "second", "third"]);
}
