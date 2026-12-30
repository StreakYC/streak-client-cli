pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentTriggerMessageScope {
    All,
    Received,
    Sent,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentTriggerMessageScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("ALL"),
            Self::Received => serializer.serialize_str("RECEIVED"),
            Self::Sent => serializer.serialize_str("SENT"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentTriggerMessageScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ALL" => Ok(Self::All),
            "RECEIVED" => Ok(Self::Received),
            "SENT" => Ok(Self::Sent),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentTriggerMessageScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "ALL"),
            Self::Received => write!(f, "RECEIVED"),
            Self::Sent => write!(f, "SENT"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
