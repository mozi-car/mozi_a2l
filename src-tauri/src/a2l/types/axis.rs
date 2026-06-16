use crate::a2l::asap2::{A2lDataType, A2lElement};
use serde::{Deserialize, Serialize};

/// A2L AXIS_PTS element.
///
/// Describes the axis data for CURVE and MAP characteristics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisPts {
    /// Common A2L element fields.
    pub base: A2lElement,

    /// Input quantity (measurement reference).
    pub input_quantity: String,

    /// Record layout reference.
    pub deposit: String,

    /// Maximum number of axis points.
    pub max_axis_points: u32,

    /// Lower physical limit.
    pub lower_limit: f64,

    /// Upper physical limit.
    pub upper_limit: f64,

    /// Data type of the axis values.
    pub data_type: A2lDataType,

    /// Optional matrix dimensions.
    pub matrix_dim: Option<Vec<usize>>,

    /// ECU memory address.
    pub address: u64,
}

impl AxisPts {
    /// Create a new AXIS_PTS with sensible defaults.
    pub fn new(name: impl Into<String>, address: u64, data_type: A2lDataType) -> Self {
        AxisPts {
            base: A2lElement {
                name: name.into(),
                long_identifier: String::new(),
                address,
                data_type: data_type.clone(),
                conversion_method: String::new(),
            },
            input_quantity: String::new(),
            deposit: String::new(),
            max_axis_points: 0,
            lower_limit: 0.0,
            upper_limit: 0.0,
            data_type,
            matrix_dim: None,
            address,
        }
    }

    /// Return the byte size of the axis data type.
    pub fn byte_size(&self) -> u64 {
        self.data_type.byte_size()
    }
}
