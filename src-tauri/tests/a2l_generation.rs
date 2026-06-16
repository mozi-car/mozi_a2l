//! Integration tests for A2L generation pipeline.
//!
//! These tests exercise the high-level `A2lWriter` (from `rust_a2l::writer`)
//! to verify that the generated A2L output conforms to the ASAM MCD-2 MC
//! specification for various symbol types and output styles.

use rust_a2l::a2l::builder::A2lBuilder;
use rust_a2l::a2l::commands::generate_a2l_from_symbols_checked;
use rust_a2l::database::schema::{A2lElementType, SymbolRecord};
use rust_a2l::types::{RwPermission, SymbolInfo, SymbolType};
use rust_a2l::writer::{A2lStyle, A2lWriter};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn make_symbol(
    name: &str,
    address: u64,
    size: u64,
    sym_type: SymbolType,
    rw: RwPermission,
    section: &str,
    dwarf_type: Option<&str>,
) -> SymbolInfo {
    SymbolInfo {
        name: name.into(),
        address,
        size,
        sym_type,
        section: section.into(),
        rw_permission: rw,
        dwarf_type: dwarf_type.map(String::from),
    }
}

fn make_measurement(name: &str, address: u64, size: u64) -> SymbolInfo {
    make_symbol(
        name,
        address,
        size,
        SymbolType::Object,
        RwPermission::ReadWrite,
        ".data",
        Some("float"),
    )
}

fn make_symbol_record(
    name: &str,
    address: u64,
    size: u64,
    type_name: &str,
    array_dimensions: Option<Vec<usize>>,
    element_type: A2lElementType,
) -> SymbolRecord {
    SymbolRecord {
        id: 1,
        name: name.to_string(),
        address,
        size,
        type_name: type_name.to_string(),
        section: ".data".to_string(),
        selected: true,
        a2l_element_type: Some(element_type),
        is_array: array_dimensions.is_some(),
        is_aggregate: false,
        array_dimensions,
        conversion_method: None,
        lower_limit: None,
        upper_limit: None,
    }
}

// ---------------------------------------------------------------------------
// Basic structure tests
// ---------------------------------------------------------------------------

#[test]
fn basic_project_and_module_headers() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "MyECU".into(), "MainMod".into());
    w.add_symbol(make_measurement("temp", 0x4000, 4));

    let out = w.generate().unwrap();

    // PROJECT header
    assert!(
        out.lines()
            .any(|l| l.trim().starts_with("/begin PROJECT MyECU")),
        "missing /begin PROJECT MyECU"
    );
    assert!(
        out.lines().any(|l| l.trim() == "/end PROJECT"),
        "missing /end PROJECT"
    );

    // MODULE header
    assert!(
        out.lines()
            .any(|l| l.trim().starts_with("/begin MODULE MainMod")),
        "missing /begin MODULE MainMod"
    );
    assert!(
        out.lines().any(|l| l.trim() == "/end MODULE"),
        "missing /end MODULE"
    );
}

#[test]
fn builder_uses_dwarf_type_and_array_shape() {
    let mut builder = A2lBuilder::new("TypedProject", "TypedModule");
    let gain = make_symbol_record(
        "cal_gain",
        0x1000,
        4,
        "float",
        None,
        A2lElementType::Measurement,
    );
    let table = make_symbol_record(
        "signed_table",
        0x2000,
        6,
        "int16_t",
        Some(vec![3]),
        A2lElementType::Characteristic,
    );

    builder.add_measurement(&gain).unwrap();
    builder.add_characteristic(&table).unwrap();
    let out = builder.build();

    assert!(out.contains("FLOAT32_IEEE"));
    assert!(out.contains("SWORD"));
    assert!(out.contains("VAL_BLK"));
    assert!(out.contains("MATRIX_DIM 3"));
}

#[test]
fn project_description_annotation() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "DescProj".into(), "Mod".into());
    w.set_description("My custom description");
    w.add_symbol(make_measurement("x", 0x1000, 4));

    let out = w.generate().unwrap();
    assert!(
        out.contains("My custom description"),
        "description not found in output"
    );
}

#[test]
fn output_ends_with_project_end() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "Proj".into(), "Mod".into());
    w.add_symbol(make_measurement("s", 0x100, 4));

    let out = w.generate().unwrap();
    let trimmed = out.trim_end();
    assert!(
        trimmed.ends_with("/end PROJECT"),
        "output should end with /end PROJECT, got: ...{}",
        &trimmed[trimmed.len().saturating_sub(50)..]
    );
}

// ---------------------------------------------------------------------------
// Symbol type mapping (size -> A2L data type)
// ---------------------------------------------------------------------------

#[test]
fn data_type_1byte_is_ubyte() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("flag", 0x100, 1));

    let out = w.generate().unwrap();
    assert!(out.contains("UBYTE"), "1-byte should map to UBYTE");
}

#[test]
fn data_type_2byte_is_uword() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("counter", 0x100, 2));

    let out = w.generate().unwrap();
    assert!(out.contains("UWORD"), "2-byte should map to UWORD");
}

#[test]
fn data_type_4byte_is_ulong() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("speed", 0x100, 4));

    let out = w.generate().unwrap();
    assert!(out.contains("ULONG"), "4-byte should map to ULONG");
}

#[test]
fn data_type_8byte_is_auint64() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("timestamp", 0x100, 8));

    let out = w.generate().unwrap();
    assert!(out.contains("A_UINT64"), "8-byte should map to A_UINT64");
}

// ---------------------------------------------------------------------------
// Style-specific output (Matlab / CANape / INCA)
// ---------------------------------------------------------------------------

#[test]
fn matlab_style_has_compu_method_block() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("s", 0x100, 4));

    let out = w.generate().unwrap();
    assert!(
        out.contains("/begin COMPU_METHOD COMPU_METHOD_IDENTITY"),
        "Matlab style should emit COMPU_METHOD block"
    );
    assert!(out.contains("/end COMPU_METHOD"));
}

#[test]
fn canape_style_has_if_data_canape_ext() {
    let mut w = A2lWriter::new(A2lStyle::CANape, "P".into(), "M".into());
    w.add_symbol(make_measurement("s", 0x100, 4));

    let out = w.generate().unwrap();
    assert!(
        out.contains("/begin IF_DATA CANAPE_EXT"),
        "CANape style should emit CANAPE_EXT"
    );
    assert!(out.contains("ADDR_ECPU"));
}

#[test]
fn inca_style_has_if_data_etas() {
    let mut w = A2lWriter::new(A2lStyle::INCA, "P".into(), "M".into());
    w.add_symbol(make_measurement("s", 0x100, 4));

    let out = w.generate().unwrap();
    assert!(
        out.contains("/begin IF_DATA ETAS"),
        "INCA style should emit ETAS IF_DATA"
    );
    assert!(out.contains("BLOB"));
}

// ---------------------------------------------------------------------------
// RW permission handling
// ---------------------------------------------------------------------------

#[test]
fn read_symbol_omits_read_write() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_symbol(
        "cal_const",
        0x2000,
        4,
        SymbolType::Object,
        RwPermission::Read,
        ".rodata",
        Some("float"),
    ));

    let out = w.generate().unwrap();
    // Read-only measurement should not have READ_WRITE
    assert!(
        !out.contains("READ_WRITE"),
        "read-only symbol should not have READ_WRITE"
    );
    // Should mention read-only in the description
    assert!(out.contains("read-only"), "should mention read-only");
}

#[test]
fn execute_symbol_produces_no_measurement() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_symbol(
        "my_func",
        0x3000,
        0x100,
        SymbolType::Func,
        RwPermission::Execute,
        ".text",
        None,
    ));

    let out = w.generate().unwrap();
    assert!(
        !out.contains("MEASUREMENT"),
        "execute (code) symbols should be skipped"
    );
}

#[test]
fn unknown_permission_treated_as_measurement() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_symbol(
        "mystery",
        0x4000,
        4,
        SymbolType::Unknown,
        RwPermission::Unknown,
        ".data",
        None,
    ));

    let out = w.generate().unwrap();
    assert!(
        out.contains("MEASUREMENT"),
        "unknown permission should still produce a MEASUREMENT"
    );
}

// ---------------------------------------------------------------------------
// Multiple symbols
// ---------------------------------------------------------------------------

#[test]
fn multiple_symbols_all_appear() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "Multi".into(), "Mod".into());
    w.add_symbols(vec![
        make_measurement("EngineSpeed", 0x4000, 4),
        make_measurement("VehicleSpeed", 0x4004, 4),
        make_measurement("CoolantTemp", 0x4008, 2),
    ]);

    let out = w.generate().unwrap();
    assert!(out.contains("EngineSpeed"));
    assert!(out.contains("VehicleSpeed"));
    assert!(out.contains("CoolantTemp"));
    // Each symbol should have a matching MEASUREMENT block
    assert_eq!(
        out.matches("/begin MEASUREMENT").count(),
        3,
        "expected 3 MEASUREMENT blocks"
    );
}

#[test]
fn add_symbols_from_iterator() {
    let symbols: Vec<SymbolInfo> = (0..5)
        .map(|i| make_measurement(&format!("sig_{}", i), 0x1000 + i * 4, 4))
        .collect();

    let mut w = A2lWriter::new(A2lStyle::Matlab, "Iter".into(), "M".into());
    w.add_symbols(symbols);

    let out = w.generate().unwrap();
    for i in 0..5 {
        assert!(out.contains(&format!("sig_{}", i)), "missing sig_{}", i);
    }
}

// ---------------------------------------------------------------------------
// Address formatting
// ---------------------------------------------------------------------------

#[test]
fn address_is_formatted_in_hex() {
    let mut w = A2lWriter::new(A2lStyle::CANape, "P".into(), "M".into());
    w.add_symbol(make_measurement("sig", 0xABCD, 4));

    let out = w.generate().unwrap();
    assert!(
        out.contains("0xABCD"),
        "address should appear in hex format"
    );
}

// ---------------------------------------------------------------------------
// Write to buffer (trait impl)
// ---------------------------------------------------------------------------

#[test]
fn write_to_vec_u8() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "Buf".into(), "M".into());
    w.add_symbol(make_measurement("x", 0x100, 4));

    let mut buf = Vec::new();
    w.write(&mut buf).unwrap();

    let text = String::from_utf8(buf).unwrap();
    assert!(text.contains("/begin PROJECT Buf"));
}

// ---------------------------------------------------------------------------
// Empty project (no symbols)
// ---------------------------------------------------------------------------

#[test]
fn empty_project_still_has_structure() {
    let w = A2lWriter::new(A2lStyle::Matlab, "Empty".into(), "M".into());

    let out = w.generate().unwrap();
    assert!(out.contains("/begin PROJECT Empty"));
    assert!(out.contains("/begin MODULE"));
    assert!(out.contains("/end MODULE"));
    assert!(out.contains("/end PROJECT"));
    assert!(!out.contains("MEASUREMENT"));
}

// ---------------------------------------------------------------------------
// Cross-style consistency
// ---------------------------------------------------------------------------

#[test]
fn all_styles_emit_same_symbol_names() {
    for style in [A2lStyle::Matlab, A2lStyle::CANape, A2lStyle::INCA] {
        let mut w = A2lWriter::new(style, "Cross".into(), "M".into());
        w.add_symbols(vec![
            make_measurement("alpha", 0x100, 4),
            make_measurement("beta", 0x200, 2),
        ]);

        let out = w.generate().unwrap();
        assert!(out.contains("alpha"), "style {:?} missing 'alpha'", style);
        assert!(out.contains("beta"), "style {:?} missing 'beta'", style);
    }
}

// ---------------------------------------------------------------------------
// MEASUREMENT block structure
// ---------------------------------------------------------------------------

#[test]
fn measurement_block_well_formed() {
    let mut w = A2lWriter::new(A2lStyle::Matlab, "P".into(), "M".into());
    w.add_symbol(make_measurement("sensor", 0x5000, 4));

    let out = w.generate().unwrap();

    // Count begin/end MEASUREMENT pairs match
    let begins = out.matches("/begin MEASUREMENT").count();
    let ends = out.matches("/end MEASUREMENT").count();
    assert_eq!(begins, 1, "expected exactly 1 MEASUREMENT begin");
    assert_eq!(ends, 1, "expected exactly 1 MEASUREMENT end");
}

#[test]
fn checked_generation_passes_a2ltool_validation() {
    let symbols = vec![
        make_symbol_record(
            "checked_measurement",
            0x1000,
            4,
            "uint32_t",
            None,
            A2lElementType::Measurement,
        ),
        make_symbol_record(
            "checked_characteristic",
            0x2000,
            16,
            "Data",
            None,
            A2lElementType::Characteristic,
        ),
    ];

    let generated =
        generate_a2l_from_symbols_checked("CheckedProject".into(), "ECU".into(), &symbols)
            .expect("checked generation should succeed");

    let loaded = a2ltool::load_string(&generated.content, false)
        .expect("formatted generated content should parse");
    assert_eq!(loaded.file.project.name, "CheckedProject");
    assert!(generated.content.contains("    /begin MODULE"));
    assert!(generated.content.contains("            /* Name"));
    assert!(generated
        .content
        .contains("/end MEASUREMENT\n\n        /begin CHARACTERISTIC"));
    assert!(
        generated.check_messages.is_empty(),
        "expected no a2ltool check messages, got {:?}",
        generated.check_messages
    );
}

#[test]
fn signed_long_layout_uses_valid_asap2_enum() {
    let symbols = vec![make_symbol_record(
        "signed_long_curve",
        0x3000,
        12,
        "int32_t",
        Some(vec![3]),
        A2lElementType::Characteristic,
    )];

    let generated =
        generate_a2l_from_symbols_checked("SignedProject".into(), "ECU".into(), &symbols)
            .expect("signed long generation should pass a2ltool parse/check");

    assert!(generated.content.contains("FNC_VALUES"));
    assert!(generated.content.contains("SLONG"));
    assert!(!generated.content.contains("FNC_VALUES  1 LONG "));
    a2ltool::load_string(&generated.content, false).expect("a2lfile must parse SLONG layouts");
}

#[test]
fn aggregate_symbol_defaults_to_val_blk() {
    let symbol = SymbolRecord {
        id: 1,
        name: "pfe_hm_noInit".to_string(),
        address: 0x24004008,
        size: 448,
        type_name: "pfe_hm_s".to_string(),
        section: ".bss".to_string(),
        selected: true,
        a2l_element_type: None,
        is_array: false,
        is_aggregate: true,
        array_dimensions: None,
        conversion_method: None,
        lower_limit: None,
        upper_limit: None,
    };

    let generated = generate_a2l_from_symbols_checked("P".into(), "M".into(), &[symbol])
        .expect("aggregate generation should succeed");

    assert!(generated
        .content
        .contains("/* Characteristic Type    */      VAL_BLK"));
    assert!(generated.content.contains("MATRIX_DIM 448"));
    assert!(
        generated.check_messages.is_empty(),
        "expected no a2ltool check messages, got {:?}",
        generated.check_messages
    );
}
