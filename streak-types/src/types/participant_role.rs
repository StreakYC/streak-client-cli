pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ParticipantRole {
    From,
    To,
    Cc,
    Bcc,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ParticipantRole {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::From => serializer.serialize_str("FROM"),
            Self::To => serializer.serialize_str("TO"),
            Self::Cc => serializer.serialize_str("CC"),
            Self::Bcc => serializer.serialize_str("BCC"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ParticipantRole {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "FROM" => Ok(Self::From),
            "TO" => Ok(Self::To),
            "CC" => Ok(Self::Cc),
            "BCC" => Ok(Self::Bcc),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ParticipantRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::From => write!(f, "FROM"),
            Self::To => write!(f, "TO"),
            Self::Cc => write!(f, "CC"),
            Self::Bcc => write!(f, "BCC"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
