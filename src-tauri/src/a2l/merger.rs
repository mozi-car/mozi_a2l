//! A2L file merger.
//!
//! Merges multiple [A2lProject] structures into one, handling duplicate
//! element names with configurable overwrite behaviour.

use super::types::a2l_project::A2lProject;
use super::types::a2l_type::ElementType;

/// Errors that can occur during merge.
#[derive(Debug, thiserror::Error)]
pub enum MergeError {
    #[error("Duplicate element '{0}' found during merge")]
    DuplicateElement(String),
    #[error("Conflict: element '{0}' exists in both projects")]
    Conflict(String),
}

/// Merge two [A2lProject] structures.
///
/// When `overwrite` is `true`, elements from `b` replace same-named elements
/// already present from `a`. When `false`, a duplicate triggers [MergeError].
pub fn merge_a2l(
    a: &A2lProject,
    b: &A2lProject,
    overwrite: bool,
) -> Result<A2lProject, MergeError> {
    let mut merged = A2lProject::new(format!("{}_{}", a.name, b.name));

    let mut existing_names: std::collections::HashSet<String> = std::collections::HashSet::new();

    for element in &a.elements {
        let name = element_name(element);
        existing_names.insert(name);
        merged.add_element(element.clone());
    }

    for element in &b.elements {
        let name = element_name(element);
        if existing_names.contains(&name) {
            if !overwrite {
                return Err(MergeError::Conflict(name));
            }
            merged.elements.retain(|e| element_name(e) != name);
        }
        existing_names.insert(name.clone());
        merged.add_element(element.clone());
    }

    merged.set_header(format!("/* Merged: {} + {} */", a.name, b.name));
    Ok(merged)
}

/// Merge a slice of [A2lProject] structures sequentially.
///
/// Projects are merged left-to-right. `overwrite` is applied at every step.
pub fn merge_many(projects: &[A2lProject], overwrite: bool) -> Result<A2lProject, MergeError> {
    if projects.is_empty() {
        return Ok(A2lProject::new("merged_empty"));
    }

    let mut acc = projects[0].clone();
    for next in &projects[1..] {
        acc = merge_a2l(&acc, next, overwrite)?;
    }
    Ok(acc)
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

fn element_name(element: &ElementType) -> String {
    match element {
        ElementType::Measurement(m) => m.base.name.clone(),
        ElementType::Characteristic(c) => c.base.name.clone(),
        ElementType::AxisPts(a) => a.base.name.clone(),
        ElementType::CompuMethod(c) => c.name.clone(),
        ElementType::RecordLayout(r) => r.name.clone(),
        ElementType::AxisDescr(a) => a.measurement.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_empty_projects() {
        let a = A2lProject::new("a");
        let b = A2lProject::new("b");
        let merged = merge_a2l(&a, &b, true).unwrap();
        assert!(merged.elements.is_empty());
    }

    #[test]
    fn test_merge_conflict_no_overwrite() {
        let mut a = A2lProject::new("a");
        let mut b = A2lProject::new("b");

        a.add_element(ElementType::Measurement(MeasurementStub::elem("x")));
        b.add_element(ElementType::Measurement(MeasurementStub::elem("x")));

        let result = merge_a2l(&a, &b, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_merge_conflict_overwrite() {
        let mut a = A2lProject::new("a");
        let mut b = A2lProject::new("b");

        a.add_element(ElementType::Measurement(MeasurementStub::elem("x")));
        b.add_element(ElementType::Measurement(MeasurementStub::elem("x")));

        let merged = merge_a2l(&a, &b, true).unwrap();
        assert_eq!(merged.elements.len(), 1);
    }

    // ---------- test-only helpers ----------

    use super::super::asap2::A2lDataType;
    use super::super::asap2::A2lElement;
    use super::super::types::measurement::Measurement;

    /// Convenience helper to build a minimal Measurement for tests.
    struct MeasurementStub;
    impl MeasurementStub {
        fn elem(name: &str) -> Measurement {
            Measurement {
                base: A2lElement {
                    name: name.to_string(),
                    long_identifier: String::new(),
                    address: 0,
                    data_type: A2lDataType::Ulong,
                    conversion_method: String::new(),
                },
                resolution: 0,
                accuracy: 0.0,
                lower_limit: 0.0,
                upper_limit: 0.0,
                read_write: false,
                bit_mask: None,
                matrix_dim: None,
                data_type: A2lDataType::Ulong,
                address: 0,
            }
        }
    }
}
