//! ASAP2 (A2L) standard constants and utilities.
//!
//! A2L version: ASAP2 V1.7.1 (ASAM MCD-2 MC)

/// ASAP2 standard version string.
pub const A2L_VERSION: &str = "1.7.1";

/// ASAP2 protocol version number (major).
pub const ASAP2_VERSION_MAJOR: u32 = 1;

/// ASAP2 protocol version number (minor).
pub const ASAP2_VERSION_MINOR: u32 = 71;

/// Default NO_COMPU_METHOD sentinel.
pub const NO_COMPU_METHOD: &str = "NO_COMPU_METHOD";

/// Default NO_INPUT_QUANTITY sentinel.
pub const NO_INPUT_QUANTITY: &str = "NO_INPUT_QUANTITY";

/// Default FLAT_LAYOUT sentinel.
pub const FLAT_LAYOUT: &str = "FLAT_LAYOUT";

/// Indentation unit (4 spaces) used in A2L output.
pub const INDENT: &str = "    ";

/// A2L data type representation with C-type mapping.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum A2lDataType {
    Ubyte,
    Uword,
    Ulong,
    Sbyte,
    Sword,
    Slong,
    AInt64,
    AUint64,
    Float32Ieee,
    Float64Ieee,
}

impl A2lDataType {
    /// Return the byte size of this data type.
    pub fn byte_size(&self) -> u64 {
        match self {
            A2lDataType::Ubyte | A2lDataType::Sbyte => 1,
            A2lDataType::Uword | A2lDataType::Sword => 2,
            A2lDataType::Ulong | A2lDataType::Slong | A2lDataType::Float32Ieee => 4,
            A2lDataType::AInt64 | A2lDataType::AUint64 | A2lDataType::Float64Ieee => 8,
        }
    }

    /// Attempt to map a C type name and size to an A2lDataType.
    pub fn from_c_type(type_name: &str, size: u64) -> Option<Self> {
        let lower = type_name.to_lowercase();
        match size {
            1 => {
                if is_unsigned_type(&lower) {
                    Some(A2lDataType::Ubyte)
                } else if is_signed_type(&lower) {
                    Some(A2lDataType::Sbyte)
                } else {
                    Some(A2lDataType::Ubyte)
                }
            }
            2 => {
                if is_unsigned_type(&lower) {
                    Some(A2lDataType::Uword)
                } else if is_signed_type(&lower) {
                    Some(A2lDataType::Sword)
                } else {
                    Some(A2lDataType::Uword)
                }
            }
            4 => {
                if lower.contains("float") {
                    Some(A2lDataType::Float32Ieee)
                } else if is_unsigned_type(&lower) {
                    Some(A2lDataType::Ulong)
                } else {
                    Some(A2lDataType::Slong)
                }
            }
            8 => {
                if lower.contains("float") || lower.contains("double") {
                    Some(A2lDataType::Float64Ieee)
                } else if is_unsigned_type(&lower) {
                    Some(A2lDataType::AUint64)
                } else {
                    Some(A2lDataType::AInt64)
                }
            }
            _ => None,
        }
    }
}

fn is_unsigned_type(lower: &str) -> bool {
    lower.contains("unsigned")
        || lower.contains("uint")
        || lower.starts_with('u')
        || lower.contains("bool")
        || lower.contains("boolean")
}

fn is_signed_type(lower: &str) -> bool {
    lower.contains("signed")
        || lower.contains("int")
        || lower.starts_with('i')
        || lower == "char"
        || lower.contains("sint")
}

impl std::fmt::Display for A2lDataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            A2lDataType::Ubyte => write!(f, "UBYTE"),
            A2lDataType::Uword => write!(f, "UWORD"),
            A2lDataType::Ulong => write!(f, "ULONG"),
            A2lDataType::Sbyte => write!(f, "SBYTE"),
            A2lDataType::Sword => write!(f, "SWORD"),
            A2lDataType::Slong => write!(f, "SLONG"),
            A2lDataType::AInt64 => write!(f, "A_INT64"),
            A2lDataType::AUint64 => write!(f, "A_UINT64"),
            A2lDataType::Float32Ieee => write!(f, "FLOAT32_IEEE"),
            A2lDataType::Float64Ieee => write!(f, "FLOAT64_IEEE"),
        }
    }
}

/// Generate the ASAP2_VERSION header line.
pub fn asap2_version_line() -> String {
    format!(
        "ASAP2_VERSION {} {}\n",
        ASAP2_VERSION_MAJOR, ASAP2_VERSION_MINOR
    )
}

/// Wrap a comment block for A2L output.
pub fn a2l_comment(text: &str) -> String {
    format!("/* {} */", text)
}

/// Common base fields shared by MEASUREMENT, CHARACTERISTIC, and AXIS_PTS.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A2lElement {
    pub name: String,
    pub long_identifier: String,
    pub address: u64,
    pub data_type: A2lDataType,
    pub conversion_method: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_string() {
        assert_eq!(A2L_VERSION, "1.7.1");
    }

    #[test]
    fn test_version_line() {
        assert_eq!(asap2_version_line(), "ASAP2_VERSION 1 71\n");
    }

    #[test]
    fn test_a2l_comment() {
        assert_eq!(a2l_comment("hello"), "/* hello */");
    }

    #[test]
    fn test_a2l_data_type_from_c_type() {
        assert_eq!(
            A2lDataType::from_c_type("uint8_t", 1),
            Some(A2lDataType::Ubyte)
        );
        assert_eq!(
            A2lDataType::from_c_type("uint16_t", 2),
            Some(A2lDataType::Uword)
        );
        assert_eq!(
            A2lDataType::from_c_type("uint32_t", 4),
            Some(A2lDataType::Ulong)
        );
        assert_eq!(
            A2lDataType::from_c_type("int32_t", 4),
            Some(A2lDataType::Slong)
        );
        assert_eq!(
            A2lDataType::from_c_type("float", 4),
            Some(A2lDataType::Float32Ieee)
        );
        assert_eq!(
            A2lDataType::from_c_type("double", 8),
            Some(A2lDataType::Float64Ieee)
        );
    }

    #[test]
    fn test_a2l_data_type_byte_size() {
        assert_eq!(A2lDataType::Ubyte.byte_size(), 1);
        assert_eq!(A2lDataType::Uword.byte_size(), 2);
        assert_eq!(A2lDataType::Ulong.byte_size(), 4);
        assert_eq!(A2lDataType::Float64Ieee.byte_size(), 8);
    }
}
