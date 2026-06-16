use crate::a2l::asap2::{A2lDataType, A2lElement};
use serde::{Deserialize, Serialize};

/// A2L MEASUREMENT element.
///
/// Represents a readable ECU-internal variable (e.g. sensor value,
/// intermediate calculation result).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measurement {
    /// Common fields shared with CHARACTERISTIC and AXIS_PTS.
    pub base: A2lElement,

    /// Resolution (scaling factor applied during measurement conversion).
    pub resolution: i32,

    /// Accuracy (maximum deviation from true value).
    pub accuracy: f64,

    /// Lower physical limit.
    pub lower_limit: f64,

    /// Upper physical limit.
    pub upper_limit: f64,

    /// Whether the measurement is writable (default: read-only).
    pub read_write: bool,

    /// Optional bit mask for extracting specific bits from the value.
    pub bit_mask: Option<u64>,

    /// Optional matrix dimensions for array-type measurements.
    pub matrix_dim: Option<Vec<usize>>,

    /// Data type (duplicated here for quick access without going through base).
    pub data_type: A2lDataType,

    /// Memory address in the ECU.
    pub address: u64,
}

impl Measurement {
    /// Create a new Measurement with sensible defaults.
    pub fn new(name: impl Into<String>, address: u64, data_type: A2lDataType) -> Self {
        Measurement {
            base: A2lElement {
                name: name.into(),
                long_identifier: String::new(),
                address,
                data_type: data_type.clone(),
                conversion_method: String::new(),
            },
            resolution: 1,
            accuracy: 0.0,
            lower_limit: 0.0,
            upper_limit: 0.0,
            read_write: false,
            bit_mask: None,
            matrix_dim: None,
            data_type,
            address,
        }
    }

    /// Return the byte size of the measurement's data type.
    pub fn byte_size(&self) -> u64 {
        self.data_type.byte_size()
    }
}
