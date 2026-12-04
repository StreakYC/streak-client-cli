pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetTimelineRequestDirection {
    Descending,
    Ascending,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetTimelineRequestDirection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Descending => serializer.serialize_str("Descending"),
            Self::Ascending => serializer.serialize_str("Ascending"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetTimelineRequestDirection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Descending" => Ok(Self::Descending),
            "Ascending" => Ok(Self::Ascending),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetTimelineRequestDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Descending => write!(f, "Descending"),
            Self::Ascending => write!(f, "Ascending"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
