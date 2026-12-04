pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListBoxesRequestSortBy {
    LastUpdatedTimestamp,
    CreationTimestamp,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListBoxesRequestSortBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::LastUpdatedTimestamp => serializer.serialize_str("lastUpdatedTimestamp"),
            Self::CreationTimestamp => serializer.serialize_str("creationTimestamp"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListBoxesRequestSortBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "lastUpdatedTimestamp" => Ok(Self::LastUpdatedTimestamp),
            "creationTimestamp" => Ok(Self::CreationTimestamp),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListBoxesRequestSortBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LastUpdatedTimestamp => write!(f, "lastUpdatedTimestamp"),
            Self::CreationTimestamp => write!(f, "creationTimestamp"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
