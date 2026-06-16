use rust_a2l::elf::dwarf::extract_variables;
use rust_a2l::elf::parser::ElfParser;
use rust_a2l::elf::symbols::extract_symbols;
use std::process::Command;

#[test]
fn parses_symbols_from_elf_bytes() {
    let exe_path = std::env::current_exe().expect("test binary path");
    let bytes = std::fs::read(&exe_path).expect("read test binary");

    let parser = ElfParser::from_bytes(bytes).expect("parse test binary as ELF");
    let symbols = extract_symbols(&parser.file);

    assert!(
        !symbols.is_empty(),
        "expected at least one symbol from {}",
        exe_path.display()
    );
}

#[test]
fn extracts_dwarf_variable_types_and_arrays() {
    let work_dir = std::env::temp_dir().join(format!("rust-a2l-dwarf-test-{}", std::process::id()));
    std::fs::create_dir_all(&work_dir).expect("create temp dir");

    let source_path = work_dir.join("types.c");
    let elf_path = work_dir.join("types");
    std::fs::write(
        &source_path,
        r#"
            #include <stdint.h>
            float cal_gain = 1.0f;
            int16_t signed_table[3] = {1, 2, 3};
            uint8_t flag = 1;
            int main(void) { return flag; }
        "#,
    )
    .expect("write C source");

    let status = Command::new("gcc")
        .arg("-g")
        .arg(&source_path)
        .arg("-o")
        .arg(&elf_path)
        .status();

    let Ok(status) = status else {
        return;
    };
    if !status.success() {
        return;
    }

    let parser = ElfParser::load(&elf_path).expect("parse generated elf");
    let variables = extract_variables(&parser);

    let cal_gain = variables
        .iter()
        .find(|variable| variable.name == "cal_gain")
        .expect("cal_gain variable");
    assert_eq!(cal_gain.type_name, "float");
    assert_eq!(cal_gain.size, 4);

    let signed_table = variables
        .iter()
        .find(|variable| variable.name == "signed_table")
        .expect("signed_table variable");
    assert!(signed_table.type_name.contains("int16_t") || signed_table.type_name.contains("short"));
    assert!(signed_table.is_array);
    assert_eq!(signed_table.array_dimensions, Some(vec![3]));
}
