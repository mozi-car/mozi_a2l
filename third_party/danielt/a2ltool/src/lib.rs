use a2lfile::{A2lError, A2lFile, A2lObjectName};
use std::panic::{AssertUnwindSafe, catch_unwind, take_hook};

pub struct LoadedA2l {
    pub file: A2lFile,
    pub warnings: Vec<String>,
}

pub fn load_string(content: &str, strict: bool) -> Result<LoadedA2l, String> {
    let (file, warnings) = a2lfile::load_from_string(content, None, strict)
        .map_err(|error| format!("a2lfile parse failed: {error}"))?;
    Ok(LoadedA2l {
        file,
        warnings: warnings.iter().map(ToString::to_string).collect(),
    })
}

pub fn write_string(file: &A2lFile) -> String {
    file.write_to_string()
}

pub fn check_string(content: &str, strict: bool) -> Result<Vec<String>, String> {
    let loaded = load_string(content, strict)?;
    Ok(check_file(&loaded.file))
}

pub fn check_file(file: &A2lFile) -> Vec<String> {
    file.check().iter().map(A2lError::to_string).collect()
}

pub fn merge_strings(a_content: &str, b_content: &str, overwrite: bool) -> Result<String, String> {
    panic_safe("a2l merge", || {
        let mut a_file = load_string(a_content, false)?.file;
        let mut b_file = load_string(b_content, false)?.file;

        if overwrite {
            remove_conflicting_module_items(&mut a_file, &b_file);
        }

        a_file.merge_modules(&mut b_file);
        Ok(write_string(&a_file))
    })
}

fn panic_safe<T>(
    context: &str,
    operation: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let previous_hook = take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(operation));
    std::panic::set_hook(previous_hook);

    result.map_err(|payload| {
        if let Some(message) = payload.downcast_ref::<&str>() {
            format!("{context} panicked: {message}")
        } else if let Some(message) = payload.downcast_ref::<String>() {
            format!("{context} panicked: {message}")
        } else {
            format!("{context} panicked")
        }
    })?
}

fn remove_conflicting_module_items(a2l_file: &mut A2lFile, merge_file: &A2lFile) {
    for module in a2l_file.project.module.iter_mut() {
        if let Some(merge_module) = merge_file.project.module.get(module.get_name()) {
            for item in merge_module.measurement.iter() {
                module.measurement.swap_remove(item.get_name());
            }
            for item in merge_module.characteristic.iter() {
                module.characteristic.swap_remove(item.get_name());
            }
            for item in merge_module.axis_pts.iter() {
                module.axis_pts.swap_remove(item.get_name());
            }
            for item in merge_module.compu_method.iter() {
                module.compu_method.swap_remove(item.get_name());
            }
            for item in merge_module.record_layout.iter() {
                module.record_layout.swap_remove(item.get_name());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A2L_A: &str = r#"
ASAP2_VERSION 1 71
/begin PROJECT P ""
  /begin MODULE M ""
    /begin MEASUREMENT A "" UBYTE NO_COMPU_METHOD 0 0 0 255
      ECU_ADDRESS 0x1000
    /end MEASUREMENT
  /end MODULE
/end PROJECT
"#;

    const A2L_B: &str = r#"
ASAP2_VERSION 1 71
/begin PROJECT P ""
  /begin MODULE M ""
    /begin MEASUREMENT B "" UWORD NO_COMPU_METHOD 0 0 0 65535
      ECU_ADDRESS 0x1002
    /end MEASUREMENT
  /end MODULE
/end PROJECT
"#;

    #[test]
    fn load_check_and_write_string() {
        let loaded = load_string(A2L_A, false).expect("load");
        assert_eq!(loaded.file.project.name, "P");
        assert!(check_file(&loaded.file).is_empty());
        assert!(write_string(&loaded.file).contains("/begin PROJECT"));
    }

    #[test]
    fn merge_strings_combines_modules() {
        let merged = merge_strings(A2L_A, A2L_B, false).expect("merge");
        let reparsed = load_string(&merged, false).expect("merged output should parse");
        let module = &reparsed.file.project.module[0];
        assert!(module.measurement.get("A").is_some());
        assert!(module.measurement.get("B").is_some());
    }
}
