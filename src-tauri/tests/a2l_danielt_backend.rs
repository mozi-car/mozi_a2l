use rust_a2l::a2l::danielt::{merge_projects, parse_project};
use rust_a2l::a2l::commands::merge_a2l_contents;
use rust_a2l::a2l::types::a2l_type::ElementType;

#[test]
fn parses_standard_a2l_through_a2lfile_backend() {
    let input = r#"
ASAP2_VERSION 1 71

/begin PROJECT danielt_project ""
    /begin MODULE engine ""
        /begin MEASUREMENT rpm
            "Engine speed"
            UWORD
            NO_COMPU_METHOD
            1
            0
            0
            8000
            ECU_ADDRESS 0x1234
        /end MEASUREMENT

        /begin RECORD_LAYOUT FLAT_LAYOUT
        /end RECORD_LAYOUT
    /end MODULE
/end PROJECT
"#;

    let project = parse_project(input).expect("a2lfile backend should parse input");

    assert_eq!(project.name, "danielt_project");
    assert!(project.elements.iter().any(|element| matches!(
        element,
        ElementType::Measurement(measurement)
            if measurement.base.name == "rpm" && measurement.base.address == 0x1234
    )));
    assert!(project.elements.iter().any(|element| matches!(
        element,
        ElementType::RecordLayout(record_layout) if record_layout.name == "FLAT_LAYOUT"
    )));
}

#[test]
fn merges_standard_a2l_through_a2lfile_backend() {
    let base = r#"
ASAP2_VERSION 1 71
/begin PROJECT p ""
    /begin MODULE m ""
        /begin MEASUREMENT rpm
            "Engine speed"
            UWORD
            NO_COMPU_METHOD
            1
            0
            0
            8000
            ECU_ADDRESS 0x1000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;
    let incoming = r#"
ASAP2_VERSION 1 71
/begin PROJECT p ""
    /begin MODULE m ""
        /begin MEASUREMENT temp
            "Temperature"
            SWORD
            NO_COMPU_METHOD
            1
            0
            -40
            150
            ECU_ADDRESS 0x2000
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#;

    let merged = merge_projects(base, incoming, false).expect("merge should succeed");
    let project = parse_project(&merged).expect("merged output should parse");

    for expected in ["rpm", "temp"] {
        assert!(
            project.elements.iter().any(|element| matches!(
                element,
                ElementType::Measurement(measurement) if measurement.base.name == expected
            )),
            "expected merged output to contain {expected}"
        );
    }
}

#[test]
fn merges_multiple_a2l_contents_left_to_right() {
    let first = a2l_with_measurement("rpm", "UWORD", "0x1000");
    let second = a2l_with_measurement("temp", "SWORD", "0x2000");
    let third = a2l_with_measurement("voltage", "UBYTE", "0x3000");

    let merged = merge_a2l_contents(&[first, second, third], false).expect("merge should succeed");
    let project = parse_project(&merged).expect("merged output should parse");

    for expected in ["rpm", "temp", "voltage"] {
        assert!(
            project.elements.iter().any(|element| matches!(
                element,
                ElementType::Measurement(measurement) if measurement.base.name == expected
            )),
            "expected merged output to contain {expected}"
        );
    }
}

fn a2l_with_measurement(name: &str, data_type: &str, address: &str) -> String {
    format!(
        r#"
ASAP2_VERSION 1 71
/begin PROJECT p ""
    /begin MODULE m ""
        /begin MEASUREMENT {name}
            "{name}"
            {data_type}
            NO_COMPU_METHOD
            1
            0
            0
            65535
            ECU_ADDRESS {address}
        /end MEASUREMENT
    /end MODULE
/end PROJECT
"#
    )
}
