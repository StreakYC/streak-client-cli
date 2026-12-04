pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Information shown in the box indicator on Gmail thread rows.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ListIndicator {
    Pipeline,
    Box_,
    Stage,
    AssignedTo,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ListIndicator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pipeline => serializer.serialize_str("pipeline"),
            Self::Box_ => serializer.serialize_str("box"),
            Self::Stage => serializer.serialize_str("stage"),
            Self::AssignedTo => serializer.serialize_str("assignedTo"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ListIndicator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pipeline" => Ok(Self::Pipeline),
            "box" => Ok(Self::Box_),
            "stage" => Ok(Self::Stage),
            "assignedTo" => Ok(Self::AssignedTo),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ListIndicator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pipeline => write!(f, "pipeline"),
            Self::Box_ => write!(f, "box"),
            Self::Stage => write!(f, "stage"),
            Self::AssignedTo => write!(f, "assignedTo"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
