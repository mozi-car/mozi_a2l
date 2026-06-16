use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum A2lElementType {
    Measurement,
    Characteristic,
    AxisPts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolRecord {
    pub id: i64,
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub type_name: String,
    pub section: String,
    pub selected: bool,
    pub a2l_element_type: Option<A2lElementType>,
    pub is_array: bool,
    pub is_aggregate: bool,
    pub array_dimensions: Option<Vec<usize>>,
    pub conversion_method: Option<String>,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
}
