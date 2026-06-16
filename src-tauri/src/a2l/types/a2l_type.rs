use serde::{Deserialize, Serialize};

/// Supported A2L data types matching the ASAM MCD-2 MC specification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DataType {
    Ubyte,
    Uword,
    Ulong,
    Sbyte,
    Sword,
    Slong,
    Float32,
    Float64,
}

impl DataType {
    /// Returns the byte size of the data type.
    pub fn byte_size(&self) -> u64 {
        match self {
            DataType::Ubyte | DataType::Sbyte => 1,
            DataType::Uword | DataType::Sword => 2,
            DataType::Ulong | DataType::Slong | DataType::Float32 => 4,
            DataType::Float64 => 8,
        }
    }
}

impl std::fmt::Display for DataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataType::Ubyte => write!(f, "UBYTE"),
            DataType::Uword => write!(f, "UWORD"),
            DataType::Ulong => write!(f, "ULONG"),
            DataType::Sbyte => write!(f, "SBYTE"),
            DataType::Sword => write!(f, "SWORD"),
            DataType::Slong => write!(f, "SLONG"),
            DataType::Float32 => write!(f, "FLOAT32_IEEE"),
            DataType::Float64 => write!(f, "FLOAT64_IEEE"),
        }
    }
}

/// Characteristic sub-type classification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CharacteristicType {
    Value,
    Curve,
    Map,
    ValBlk,
    ASCII,
}

impl std::fmt::Display for CharacteristicType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CharacteristicType::Value => write!(f, "VALUE"),
            CharacteristicType::Curve => write!(f, "CURVE"),
            CharacteristicType::Map => write!(f, "MAP"),
            CharacteristicType::ValBlk => write!(f, "VAL_BLK"),
            CharacteristicType::ASCII => write!(f, "ASCII"),
        }
    }
}

/// Conversion method for translating raw ECU values to physical representations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConversionMethod {
    Linear {
        factor: f64,
        offset: f64,
    },
    TextTable(Vec<(i64, String)>),
    Identical,
    TabNoIntp(Vec<(f64, f64)>),
    RatFunc {
        p1: f64,
        p2: f64,
        p3: f64,
        p4: f64,
        p5: f64,
        p6: f64,
    },
}

/// Base fields shared by MEASUREMENT, CHARACTERISTIC, and AXIS_PTS elements.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A2lElement {
    /// Short name (C identifier).
    pub name: String,
    /// Long description / display string.
    pub long_identifier: String,
    /// Memory address in the ECU address space.
    pub address: u64,
    /// Data type of the raw value.
    pub data_type: DataType,
    /// Name of the COMPU_METHOD used for conversion.
    pub conversion_method: String,
}

/// Wrapper enum for all A2L element types.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ElementType {
    Measurement(Measurement),
    Characteristic(Characteristic),
    AxisPts(AxisPts),
    CompuMethod(CompuMethod),
    RecordLayout(RecordLayout),
    AxisDescr(AxisDescr),
}

// ---------------------------------------------------------------------------
// Re-exports from the new type system (individual modules).
// ---------------------------------------------------------------------------

// Re-export the new types so existing code that uses a2l_type::* still works.
pub use super::axis::AxisPts;
pub use super::characteristic::{AxisRef, Characteristic};
pub use super::compu_method::{CompuMethod, ConversionType};
pub use super::measurement::Measurement;

/// RECORD_LAYOUT element -- defines memory layout for calibration data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordLayout {
    pub name: String,
    pub entries: Vec<RecordEntry>,
}

/// Individual entry within a RECORD_LAYOUT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordEntry {
    pub data_type: DataType,
    pub offset: i64,
}

/// AXIS_DESCR element -- describes axis characteristics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisDescr {
    pub axis_type: String,
    pub measurement: String,
    pub conversion_method: String,
    pub max_axis_points: u32,
    pub lower_limit: f64,
    pub upper_limit: f64,
}
