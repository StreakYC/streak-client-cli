pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Status {
    Draft,
    Sent,
    Rejected,
    ResolvedUnknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for Status {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Draft => serializer.serialize_str("DRAFT"),
            Self::Sent => serializer.serialize_str("SENT"),
            Self::Rejected => serializer.serialize_str("REJECTED"),
            Self::ResolvedUnknown => serializer.serialize_str("RESOLVED_UNKNOWN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for Status {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "DRAFT" => Ok(Self::Draft),
            "SENT" => Ok(Self::Sent),
            "REJECTED" => Ok(Self::Rejected),
            "RESOLVED_UNKNOWN" => Ok(Self::ResolvedUnknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft => write!(f, "DRAFT"),
            Self::Sent => write!(f, "SENT"),
            Self::Rejected => write!(f, "REJECTED"),
            Self::ResolvedUnknown => write!(f, "RESOLVED_UNKNOWN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
