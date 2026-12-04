pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebHookEvent {
    BoxCreate,
    BoxPresenceChanged,
    StageCreate,
    BoxNewEmailAddress,
    BoxEdit,
    BoxChangeStage,
    BoxChangePipeline,
    BoxDelete,
    CommentCreate,
    TaskCreate,
    TaskComplete,
    TaskDue,
    TaskUpdated,
    BoxNewEmailReceived,
    ContactCreate,
    OrgCreate,
    ContactUpdate,
    OrgUpdate,
    ContactDelete,
    OrgDelete,
    MeetingCreate,
    MeetingUpdate,
    ThreadAddedToBox,
    ThreadRemovedFromBox,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebHookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BoxCreate => serializer.serialize_str("BOX_CREATE"),
            Self::BoxPresenceChanged => serializer.serialize_str("BOX_PRESENCE_CHANGED"),
            Self::StageCreate => serializer.serialize_str("STAGE_CREATE"),
            Self::BoxNewEmailAddress => serializer.serialize_str("BOX_NEW_EMAIL_ADDRESS"),
            Self::BoxEdit => serializer.serialize_str("BOX_EDIT"),
            Self::BoxChangeStage => serializer.serialize_str("BOX_CHANGE_STAGE"),
            Self::BoxChangePipeline => serializer.serialize_str("BOX_CHANGE_PIPELINE"),
            Self::BoxDelete => serializer.serialize_str("BOX_DELETE"),
            Self::CommentCreate => serializer.serialize_str("COMMENT_CREATE"),
            Self::TaskCreate => serializer.serialize_str("TASK_CREATE"),
            Self::TaskComplete => serializer.serialize_str("TASK_COMPLETE"),
            Self::TaskDue => serializer.serialize_str("TASK_DUE"),
            Self::TaskUpdated => serializer.serialize_str("TASK_UPDATED"),
            Self::BoxNewEmailReceived => serializer.serialize_str("BOX_NEW_EMAIL_RECEIVED"),
            Self::ContactCreate => serializer.serialize_str("CONTACT_CREATE"),
            Self::OrgCreate => serializer.serialize_str("ORG_CREATE"),
            Self::ContactUpdate => serializer.serialize_str("CONTACT_UPDATE"),
            Self::OrgUpdate => serializer.serialize_str("ORG_UPDATE"),
            Self::ContactDelete => serializer.serialize_str("CONTACT_DELETE"),
            Self::OrgDelete => serializer.serialize_str("ORG_DELETE"),
            Self::MeetingCreate => serializer.serialize_str("MEETING_CREATE"),
            Self::MeetingUpdate => serializer.serialize_str("MEETING_UPDATE"),
            Self::ThreadAddedToBox => serializer.serialize_str("THREAD_ADDED_TO_BOX"),
            Self::ThreadRemovedFromBox => serializer.serialize_str("THREAD_REMOVED_FROM_BOX"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebHookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "BOX_CREATE" => Ok(Self::BoxCreate),
            "BOX_PRESENCE_CHANGED" => Ok(Self::BoxPresenceChanged),
            "STAGE_CREATE" => Ok(Self::StageCreate),
            "BOX_NEW_EMAIL_ADDRESS" => Ok(Self::BoxNewEmailAddress),
            "BOX_EDIT" => Ok(Self::BoxEdit),
            "BOX_CHANGE_STAGE" => Ok(Self::BoxChangeStage),
            "BOX_CHANGE_PIPELINE" => Ok(Self::BoxChangePipeline),
            "BOX_DELETE" => Ok(Self::BoxDelete),
            "COMMENT_CREATE" => Ok(Self::CommentCreate),
            "TASK_CREATE" => Ok(Self::TaskCreate),
            "TASK_COMPLETE" => Ok(Self::TaskComplete),
            "TASK_DUE" => Ok(Self::TaskDue),
            "TASK_UPDATED" => Ok(Self::TaskUpdated),
            "BOX_NEW_EMAIL_RECEIVED" => Ok(Self::BoxNewEmailReceived),
            "CONTACT_CREATE" => Ok(Self::ContactCreate),
            "ORG_CREATE" => Ok(Self::OrgCreate),
            "CONTACT_UPDATE" => Ok(Self::ContactUpdate),
            "ORG_UPDATE" => Ok(Self::OrgUpdate),
            "CONTACT_DELETE" => Ok(Self::ContactDelete),
            "ORG_DELETE" => Ok(Self::OrgDelete),
            "MEETING_CREATE" => Ok(Self::MeetingCreate),
            "MEETING_UPDATE" => Ok(Self::MeetingUpdate),
            "THREAD_ADDED_TO_BOX" => Ok(Self::ThreadAddedToBox),
            "THREAD_REMOVED_FROM_BOX" => Ok(Self::ThreadRemovedFromBox),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebHookEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BoxCreate => write!(f, "BOX_CREATE"),
            Self::BoxPresenceChanged => write!(f, "BOX_PRESENCE_CHANGED"),
            Self::StageCreate => write!(f, "STAGE_CREATE"),
            Self::BoxNewEmailAddress => write!(f, "BOX_NEW_EMAIL_ADDRESS"),
            Self::BoxEdit => write!(f, "BOX_EDIT"),
            Self::BoxChangeStage => write!(f, "BOX_CHANGE_STAGE"),
            Self::BoxChangePipeline => write!(f, "BOX_CHANGE_PIPELINE"),
            Self::BoxDelete => write!(f, "BOX_DELETE"),
            Self::CommentCreate => write!(f, "COMMENT_CREATE"),
            Self::TaskCreate => write!(f, "TASK_CREATE"),
            Self::TaskComplete => write!(f, "TASK_COMPLETE"),
            Self::TaskDue => write!(f, "TASK_DUE"),
            Self::TaskUpdated => write!(f, "TASK_UPDATED"),
            Self::BoxNewEmailReceived => write!(f, "BOX_NEW_EMAIL_RECEIVED"),
            Self::ContactCreate => write!(f, "CONTACT_CREATE"),
            Self::OrgCreate => write!(f, "ORG_CREATE"),
            Self::ContactUpdate => write!(f, "CONTACT_UPDATE"),
            Self::OrgUpdate => write!(f, "ORG_UPDATE"),
            Self::ContactDelete => write!(f, "CONTACT_DELETE"),
            Self::OrgDelete => write!(f, "ORG_DELETE"),
            Self::MeetingCreate => write!(f, "MEETING_CREATE"),
            Self::MeetingUpdate => write!(f, "MEETING_UPDATE"),
            Self::ThreadAddedToBox => write!(f, "THREAD_ADDED_TO_BOX"),
            Self::ThreadRemovedFromBox => write!(f, "THREAD_REMOVED_FROM_BOX"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
