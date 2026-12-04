pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Visibility {
    None,
    Existence,
    Metadata,
    Full,
    ReplyTo,
    Blacklist,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for Visibility {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::None => serializer.serialize_str("NONE"),
            Self::Existence => serializer.serialize_str("EXISTENCE"),
            Self::Metadata => serializer.serialize_str("METADATA"),
            Self::Full => serializer.serialize_str("FULL"),
            Self::ReplyTo => serializer.serialize_str("REPLY_TO"),
            Self::Blacklist => serializer.serialize_str("BLACKLIST"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for Visibility {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NONE" => Ok(Self::None),
            "EXISTENCE" => Ok(Self::Existence),
            "METADATA" => Ok(Self::Metadata),
            "FULL" => Ok(Self::Full),
            "REPLY_TO" => Ok(Self::ReplyTo),
            "BLACKLIST" => Ok(Self::Blacklist),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "NONE"),
            Self::Existence => write!(f, "EXISTENCE"),
            Self::Metadata => write!(f, "METADATA"),
            Self::Full => write!(f, "FULL"),
            Self::ReplyTo => write!(f, "REPLY_TO"),
            Self::Blacklist => write!(f, "BLACKLIST"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
