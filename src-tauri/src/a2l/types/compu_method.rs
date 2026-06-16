use serde::{Deserialize, Serialize};

/// Conversion method variants for translating raw ECU values to physical values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConversionType {
    /// Linear conversion: `phys = raw * factor + offset`.
    Linear { factor: f64, offset: f64 },
    /// Text table (enumeration): maps integer raw values to string labels.
    TextTable(Vec<(i64, String)>),
    /// Identical (no conversion needed).
    Identical,
    /// Table with no interpolation: list of `(raw, phys)` pairs.
    TabNoIntp(Vec<(f64, f64)>),
    /// Rational function: `phys = (p1*raw + p2) / (p3*raw + p4)` with limits p5, p6.
    RatFunc {
        p1: f64,
        p2: f64,
        p3: f64,
        p4: f64,
        p5: f64,
        p6: f64,
    },
}

/// A2L COMPU_METHOD element.
///
/// Defines how raw ECU values are converted to (and from) physical representations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompuMethod {
    /// Unique name of the computation method.
    pub name: String,

    /// Human-readable description.
    pub description: String,

    /// The conversion rule.
    pub conversion_type: ConversionType,

    /// Optional unit string (e.g. "rpm", "km/h").
    pub unit: Option<String>,

    /// Optional format specifier (e.g. "%.2f").
    pub format: Option<String>,
}

impl CompuMethod {
    /// Create a new COMPU_METHOD with identical conversion.
    pub fn new(name: impl Into<String>) -> Self {
        CompuMethod {
            name: name.into(),
            description: String::new(),
            conversion_type: ConversionType::Identical,
            unit: None,
            format: None,
        }
    }

    /// Create a linear conversion method.
    pub fn linear(name: impl Into<String>, factor: f64, offset: f64) -> Self {
        CompuMethod {
            name: name.into(),
            description: String::new(),
            conversion_type: ConversionType::Linear { factor, offset },
            unit: None,
            format: None,
        }
    }
}
