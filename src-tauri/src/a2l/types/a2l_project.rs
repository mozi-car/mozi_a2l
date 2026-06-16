use super::a2l_type::ElementType;
use serde::{Deserialize, Serialize};

/// Top-level A2L project container.
///
/// An A2L file (ASAM MCD-2 Measurement Calibration Data) describes ECU
/// measurements, characteristics, and calibration data.  This struct is the
/// in-memory representation of a parsed or hand-built A2L project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A2lProject {
    /// Project name (appears in the `/begin PROJECT <name>` header).
    pub name: String,
    /// ASAP2 version string, typically `"1.7.1"`.
    pub version: String,
    /// All A2L elements (measurements, characteristics, etc.) in document order.
    pub elements: Vec<ElementType>,
    /// Raw header comment block emitted at the top of the file.
    pub header: String,
}

impl A2lProject {
    /// Create a new empty project with the given name.
    ///
    /// The version defaults to `"1.7.1"` and the element list is empty.
    pub fn new(name: impl Into<String>) -> Self {
        A2lProject {
            name: name.into(),
            version: "1.7.1".to_string(),
            elements: Vec::new(),
            header: String::new(),
        }
    }

    /// Append an element to the project.
    pub fn add_element(&mut self, element: ElementType) {
        self.elements.push(element);
    }

    /// Replace the header comment block.
    pub fn set_header(&mut self, header: impl Into<String>) {
        self.header = header.into();
    }

    /// Return the number of elements in the project.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Return `true` if the project contains no elements.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Iterate over all measurement elements.
    pub fn measurements(&self) -> impl Iterator<Item = &super::a2l_type::Measurement> {
        self.elements.iter().filter_map(|e| match e {
            ElementType::Measurement(m) => Some(m),
            _ => None,
        })
    }

    /// Iterate over all characteristic elements.
    pub fn characteristics(&self) -> impl Iterator<Item = &super::a2l_type::Characteristic> {
        self.elements.iter().filter_map(|e| match e {
            ElementType::Characteristic(c) => Some(c),
            _ => None,
        })
    }

    /// Iterate over all axis-points elements.
    pub fn axis_pts(&self) -> impl Iterator<Item = &super::a2l_type::AxisPts> {
        self.elements.iter().filter_map(|e| match e {
            ElementType::AxisPts(a) => Some(a),
            _ => None,
        })
    }

    /// Iterate over all computation-method elements.
    pub fn compu_methods(&self) -> impl Iterator<Item = &super::a2l_type::CompuMethod> {
        self.elements.iter().filter_map(|e| match e {
            ElementType::CompuMethod(c) => Some(c),
            _ => None,
        })
    }

    /// Iterate over all record-layout elements.
    pub fn record_layouts(&self) -> impl Iterator<Item = &super::a2l_type::RecordLayout> {
        self.elements.iter().filter_map(|e| match e {
            ElementType::RecordLayout(r) => Some(r),
            _ => None,
        })
    }
}
