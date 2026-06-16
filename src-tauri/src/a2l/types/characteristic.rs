use crate::a2l::asap2::A2lElement;
use serde::{Deserialize, Serialize};

/// Discriminator for CHARACTERISTIC sub-types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CharacteristicType {
    /// Scalar value.
    Value,
    /// 1-D array (curve).
    Curve,
    /// 2-D array (map).
    Map,
    /// Value block (multi-dimensional array).
    ValBlk,
    /// ASCII string.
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

/// A2L CHARACTERISTIC element.
///
/// Represents a calibratable parameter (tunable value) in the ECU.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Characteristic {
    /// Common A2L element fields.
    pub base: A2lElement,

    /// Sub-type (Value, Curve, Map, ValBlk, ASCII).
    pub characteristic_type: CharacteristicType,

    /// ECU memory address.
    pub address: u64,

    /// Record layout reference (how data is laid out in memory).
    pub deposit: String,

    /// Maximum allowed difference between original and rounded value.
    pub max_diff: f64,

    /// Lower physical limit.
    pub lower_limit: f64,

    /// Upper physical limit.
    pub upper_limit: f64,

    /// Optional matrix dimensions for array-type characteristics.
    pub matrix_dim: Option<Vec<usize>>,

    /// Optional axis references (for CURVE / MAP types).
    pub axis_refs: Option<Vec<AxisRef>>,
}

/// Reference to an AXIS_PTS from within a CHARACTERISTIC.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisRef {
    pub axis_pts: String,
    pub input_quantity: String,
    pub conversion_method: String,
    pub max_axis_points: u32,
    pub lower_limit: f64,
    pub upper_limit: f64,
}

impl Characteristic {
    /// Create a new CHARACTERISTIC with sensible defaults.
    pub fn new(
        name: impl Into<String>,
        address: u64,
        data_type: crate::a2l::asap2::A2lDataType,
    ) -> Self {
        Characteristic {
            base: A2lElement {
                name: name.into(),
                long_identifier: String::new(),
                address,
                data_type,
                conversion_method: String::new(),
            },
            characteristic_type: CharacteristicType::Value,
            address,
            deposit: String::new(),
            max_diff: 0.0,
            lower_limit: 0.0,
            upper_limit: 0.0,
            matrix_dim: None,
            axis_refs: None,
        }
    }

    /// Return the byte size of the characteristic's data type.
    pub fn byte_size(&self) -> u64 {
        self.base.data_type.byte_size()
    }
}
