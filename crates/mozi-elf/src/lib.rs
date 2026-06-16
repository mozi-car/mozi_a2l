//! Standalone ELF parsing library for mozi.-a2l.
//!
//! Rust API:
//! - [`ElfParser::load`] / [`ElfParser::from_bytes`]
//! - [`pipeline::extract_importable_symbols`]
//! - [`dwarf::extract_variables`]
//!
//! Dynamic library ABI:
//! - [`mozi_elf_parse_file_json`] returns imported symbols and stats as JSON.
//! - [`mozi_elf_free_string`] releases returned strings.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;

pub mod dwarf;
pub mod parser;
pub mod pipeline;
pub mod symbols;

pub use parser::ElfParser;
pub use symbols::SymbolEntry;

#[derive(serde::Serialize)]
struct FfiResponse<T: serde::Serialize> {
    ok: bool,
    result: Option<T>,
    error: Option<String>,
}

#[no_mangle]
pub extern "C" fn mozi_elf_parse_file_json(path: *const c_char) -> *mut c_char {
    let response = parse_file_json_response(path);
    let json = serde_json::to_string(&response).unwrap_or_else(|error| {
        format!(r#"{{"ok":false,"result":null,"error":"failed to serialize response: {error}"}}"#)
    });
    CString::new(json)
        .unwrap_or_else(|_| {
            CString::new(r#"{"ok":false,"result":null,"error":"response contains nul byte"}"#)
                .unwrap()
        })
        .into_raw()
}

#[no_mangle]
pub extern "C" fn mozi_elf_free_string(value: *mut c_char) {
    if value.is_null() {
        return;
    }

    unsafe {
        drop(CString::from_raw(value));
    }
}

fn parse_file_json_response(path: *const c_char) -> FfiResponse<pipeline::ElfImportResult> {
    if path.is_null() {
        return FfiResponse {
            ok: false,
            result: None,
            error: Some("path is null".to_string()),
        };
    }

    let path = unsafe { CStr::from_ptr(path) };
    let path = match path.to_str() {
        Ok(path) => PathBuf::from(path),
        Err(error) => {
            return FfiResponse {
                ok: false,
                result: None,
                error: Some(format!("path is not valid UTF-8: {error}")),
            };
        }
    };

    match ElfParser::load(&path).map(|parser| pipeline::extract_importable_symbols(&parser)) {
        Ok(result) => FfiResponse {
            ok: true,
            result: Some(result),
            error: None,
        },
        Err(error) => FfiResponse {
            ok: false,
            result: None,
            error: Some(error.to_string()),
        },
    }
}
