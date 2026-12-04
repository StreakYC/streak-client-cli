pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValidationErrorType {
    DenyEdit,
    FieldSet,
    FieldNotSet,
    FormulaError,
    Formula,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ValidationErrorType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DenyEdit => serializer.serialize_str("DENY_EDIT"),
            Self::FieldSet => serializer.serialize_str("FIELD_SET"),
            Self::FieldNotSet => serializer.serialize_str("FIELD_NOT_SET"),
            Self::FormulaError => serializer.serialize_str("FORMULA_ERROR"),
            Self::Formula => serializer.serialize_str("FORMULA"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ValidationErrorType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "DENY_EDIT" => Ok(Self::DenyEdit),
            "FIELD_SET" => Ok(Self::FieldSet),
            "FIELD_NOT_SET" => Ok(Self::FieldNotSet),
            "FORMULA_ERROR" => Ok(Self::FormulaError),
            "FORMULA" => Ok(Self::Formula),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ValidationErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DenyEdit => write!(f, "DENY_EDIT"),
            Self::FieldSet => write!(f, "FIELD_SET"),
            Self::FieldNotSet => write!(f, "FIELD_NOT_SET"),
            Self::FormulaError => write!(f, "FORMULA_ERROR"),
            Self::Formula => write!(f, "FORMULA"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
