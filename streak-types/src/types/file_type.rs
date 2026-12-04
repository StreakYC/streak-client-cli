pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileType {
    File,
    Drive,
    GmailApi,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for FileType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::File => serializer.serialize_str("FILE"),
            Self::Drive => serializer.serialize_str("DRIVE"),
            Self::GmailApi => serializer.serialize_str("GMAIL_API"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for FileType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "FILE" => Ok(Self::File),
            "DRIVE" => Ok(Self::Drive),
            "GMAIL_API" => Ok(Self::GmailApi),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File => write!(f, "FILE"),
            Self::Drive => write!(f, "DRIVE"),
            Self::GmailApi => write!(f, "GMAIL_API"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
