pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentTriggerBoxScope {
    AssignedToAgent,
    SharedPipelines,
    SpecificPipelines,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentTriggerBoxScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AssignedToAgent => serializer.serialize_str("ASSIGNED_TO_AGENT"),
            Self::SharedPipelines => serializer.serialize_str("SHARED_PIPELINES"),
            Self::SpecificPipelines => serializer.serialize_str("SPECIFIC_PIPELINES"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentTriggerBoxScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ASSIGNED_TO_AGENT" => Ok(Self::AssignedToAgent),
            "SHARED_PIPELINES" => Ok(Self::SharedPipelines),
            "SPECIFIC_PIPELINES" => Ok(Self::SpecificPipelines),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentTriggerBoxScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AssignedToAgent => write!(f, "ASSIGNED_TO_AGENT"),
            Self::SharedPipelines => write!(f, "SHARED_PIPELINES"),
            Self::SpecificPipelines => write!(f, "SPECIFIC_PIPELINES"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
