pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAgentSessionsRequestDirection {
    Older,
    Newer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAgentSessionsRequestDirection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Older => serializer.serialize_str("older"),
            Self::Newer => serializer.serialize_str("newer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetAgentSessionsRequestDirection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "older" => Ok(Self::Older),
            "newer" => Ok(Self::Newer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAgentSessionsRequestDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Older => write!(f, "older"),
            Self::Newer => write!(f, "newer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
