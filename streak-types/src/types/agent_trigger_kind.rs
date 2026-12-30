pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentTriggerKind {
    BoxUpdated,
    BoxAssignmentChanged,
    MentionedInComment,
    BoxCreated,
    BoxStageChanged,
    Schedule,
    Webhook,
    IncomingMessage,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentTriggerKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BoxUpdated => serializer.serialize_str("BOX_UPDATED"),
            Self::BoxAssignmentChanged => serializer.serialize_str("BOX_ASSIGNMENT_CHANGED"),
            Self::MentionedInComment => serializer.serialize_str("MENTIONED_IN_COMMENT"),
            Self::BoxCreated => serializer.serialize_str("BOX_CREATED"),
            Self::BoxStageChanged => serializer.serialize_str("BOX_STAGE_CHANGED"),
            Self::Schedule => serializer.serialize_str("SCHEDULE"),
            Self::Webhook => serializer.serialize_str("WEBHOOK"),
            Self::IncomingMessage => serializer.serialize_str("INCOMING_MESSAGE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentTriggerKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "BOX_UPDATED" => Ok(Self::BoxUpdated),
            "BOX_ASSIGNMENT_CHANGED" => Ok(Self::BoxAssignmentChanged),
            "MENTIONED_IN_COMMENT" => Ok(Self::MentionedInComment),
            "BOX_CREATED" => Ok(Self::BoxCreated),
            "BOX_STAGE_CHANGED" => Ok(Self::BoxStageChanged),
            "SCHEDULE" => Ok(Self::Schedule),
            "WEBHOOK" => Ok(Self::Webhook),
            "INCOMING_MESSAGE" => Ok(Self::IncomingMessage),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentTriggerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BoxUpdated => write!(f, "BOX_UPDATED"),
            Self::BoxAssignmentChanged => write!(f, "BOX_ASSIGNMENT_CHANGED"),
            Self::MentionedInComment => write!(f, "MENTIONED_IN_COMMENT"),
            Self::BoxCreated => write!(f, "BOX_CREATED"),
            Self::BoxStageChanged => write!(f, "BOX_STAGE_CHANGED"),
            Self::Schedule => write!(f, "SCHEDULE"),
            Self::Webhook => write!(f, "WEBHOOK"),
            Self::IncomingMessage => write!(f, "INCOMING_MESSAGE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
