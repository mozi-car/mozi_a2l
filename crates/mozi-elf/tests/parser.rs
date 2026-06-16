use std::ffi::{CStr, CString};

#[test]
fn rust_api_parses_current_test_binary() {
    let exe_path = std::env::current_exe().expect("test binary path");
    let parser = mozi_elf::ElfParser::load(&exe_path).expect("parse current test binary as ELF");
    let symbols = mozi_elf::symbols::extract_symbols(&parser.file);

    assert!(
        !symbols.is_empty(),
        "expected symbols from {}",
        exe_path.display()
    );
}

#[test]
fn c_abi_returns_json_response() {
    let exe_path = std::env::current_exe().expect("test binary path");
    let path = CString::new(exe_path.to_string_lossy().as_bytes()).expect("cstring path");

    let value = mozi_elf::mozi_elf_parse_file_json(path.as_ptr());
    assert!(!value.is_null());

    let json = unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .to_string();
    mozi_elf::mozi_elf_free_string(value);

    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid json response");
    assert_eq!(parsed["ok"], true);
    assert!(
        parsed["result"]["stats"]["raw_symbols"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
}
