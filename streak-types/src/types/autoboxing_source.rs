pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AutoboxingSource {
    Autoboxing,
    EmailFilter,
    Flow,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AutoboxingSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Autoboxing => serializer.serialize_str("AUTOBOXING"),
            Self::EmailFilter => serializer.serialize_str("EMAIL_FILTER"),
            Self::Flow => serializer.serialize_str("FLOW"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AutoboxingSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "AUTOBOXING" => Ok(Self::Autoboxing),
            "EMAIL_FILTER" => Ok(Self::EmailFilter),
            "FLOW" => Ok(Self::Flow),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AutoboxingSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Autoboxing => write!(f, "AUTOBOXING"),
            Self::EmailFilter => write!(f, "EMAIL_FILTER"),
            Self::Flow => write!(f, "FLOW"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
