pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum AgentTriggerBody {
        #[serde(rename = "BOX_UPDATED")]
        #[non_exhaustive]
        BoxUpdated {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(rename = "boxScope")]
            box_scope: AgentTriggerBoxScope,
            #[serde(rename = "pipelineKeys")]
            #[serde(skip_serializing_if = "Option::is_none")]
            pipeline_keys: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "BOX_ASSIGNMENT_CHANGED")]
        #[non_exhaustive]
        BoxAssignmentChanged {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "MENTIONED_IN_COMMENT")]
        #[non_exhaustive]
        MentionedInComment {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "BOX_CREATED")]
        #[non_exhaustive]
        BoxCreated {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(rename = "pipelineKeys")]
            #[serde(default)]
            pipeline_keys: Vec<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "BOX_STAGE_CHANGED")]
        #[non_exhaustive]
        BoxStageChanged {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(rename = "pipelineKey")]
            #[serde(default)]
            pipeline_key: String,
            #[serde(rename = "enteringStageKey")]
            #[serde(skip_serializing_if = "Option::is_none")]
            entering_stage_key: Option<String>,
            #[serde(rename = "leavingStageKey")]
            #[serde(skip_serializing_if = "Option::is_none")]
            leaving_stage_key: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "SCHEDULE")]
        #[non_exhaustive]
        Schedule {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(default)]
            rrule: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "WEBHOOK")]
        #[non_exhaustive]
        Webhook {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        #[serde(rename = "INCOMING_MESSAGE")]
        #[non_exhaustive]
        IncomingMessage {
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
            #[serde(rename = "inboxScope")]
            inbox_scope: AgentTriggerInboxScope,
            #[serde(rename = "teamMemberUserKeys")]
            #[serde(skip_serializing_if = "Option::is_none")]
            team_member_user_keys: Option<Vec<String>>,
            #[serde(rename = "messageScope")]
            message_scope: AgentTriggerMessageScope,
            #[serde(skip_serializing_if = "Option::is_none")]
            id: Option<String>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl AgentTriggerBody {
    pub fn box_updated(box_scope: AgentTriggerBoxScope, id: Option<Option<String>>) -> Self {
        Self::BoxUpdated { id: None, box_scope, pipeline_keys: None, id }
    }

    pub fn box_assignment_changed(id: Option<Option<String>>) -> Self {
        Self::BoxAssignmentChanged { id: None, id }
    }

    pub fn mentioned_in_comment(id: Option<Option<String>>) -> Self {
        Self::MentionedInComment { id: None, id }
    }

    pub fn box_created(pipeline_keys: Vec<String>, id: Option<Option<String>>) -> Self {
        Self::BoxCreated { id: None, pipeline_keys, id }
    }

    pub fn box_stage_changed(pipeline_key: String, id: Option<Option<String>>) -> Self {
        Self::BoxStageChanged { id: None, pipeline_key, entering_stage_key: None, leaving_stage_key: None, id }
    }

    pub fn schedule(rrule: String, id: Option<Option<String>>) -> Self {
        Self::Schedule { id: None, rrule, id }
    }

    pub fn webhook(id: Option<Option<String>>) -> Self {
        Self::Webhook { id: None, id }
    }

    pub fn incoming_message(inbox_scope: AgentTriggerInboxScope, message_scope: AgentTriggerMessageScope, id: Option<Option<String>>) -> Self {
        Self::IncomingMessage { id: None, inbox_scope, team_member_user_keys: None, message_scope, id }
    }

    pub fn box_updated_with_id(id: String, box_scope: AgentTriggerBoxScope, pipeline_keys: Option<Vec<String>>, id: Option<Option<String>>) -> Self {
        Self::BoxUpdated { id: Some(id), box_scope, pipeline_keys, id }
    }

    pub fn box_updated_with_pipeline_keys(id: Option<String>, box_scope: AgentTriggerBoxScope, pipeline_keys: Vec<String>, id: Option<Option<String>>) -> Self {
        Self::BoxUpdated { id, box_scope, pipeline_keys: Some(pipeline_keys), id }
    }

    pub fn box_assignment_changed_with_id(id: String, id: Option<Option<String>>) -> Self {
        Self::BoxAssignmentChanged { id: Some(id), id }
    }

    pub fn mentioned_in_comment_with_id(id: String, id: Option<Option<String>>) -> Self {
        Self::MentionedInComment { id: Some(id), id }
    }

    pub fn box_created_with_id(id: String, pipeline_keys: Vec<String>, id: Option<Option<String>>) -> Self {
        Self::BoxCreated { id: Some(id), pipeline_keys, id }
    }

    pub fn box_stage_changed_with_id(id: String, pipeline_key: String, entering_stage_key: Option<String>, leaving_stage_key: Option<String>, id: Option<Option<String>>) -> Self {
        Self::BoxStageChanged { id: Some(id), pipeline_key, entering_stage_key, leaving_stage_key, id }
    }

    pub fn box_stage_changed_with_entering_stage_key(id: Option<String>, pipeline_key: String, entering_stage_key: String, leaving_stage_key: Option<String>, id: Option<Option<String>>) -> Self {
        Self::BoxStageChanged { id, pipeline_key, entering_stage_key: Some(entering_stage_key), leaving_stage_key, id }
    }

    pub fn box_stage_changed_with_leaving_stage_key(id: Option<String>, pipeline_key: String, entering_stage_key: Option<String>, leaving_stage_key: String, id: Option<Option<String>>) -> Self {
        Self::BoxStageChanged { id, pipeline_key, entering_stage_key, leaving_stage_key: Some(leaving_stage_key), id }
    }

    pub fn schedule_with_id(id: String, rrule: String, id: Option<Option<String>>) -> Self {
        Self::Schedule { id: Some(id), rrule, id }
    }

    pub fn webhook_with_id(id: String, id: Option<Option<String>>) -> Self {
        Self::Webhook { id: Some(id), id }
    }

    pub fn incoming_message_with_id(id: String, inbox_scope: AgentTriggerInboxScope, team_member_user_keys: Option<Vec<String>>, message_scope: AgentTriggerMessageScope, id: Option<Option<String>>) -> Self {
        Self::IncomingMessage { id: Some(id), inbox_scope, team_member_user_keys, message_scope, id }
    }

    pub fn incoming_message_with_team_member_user_keys(id: Option<String>, inbox_scope: AgentTriggerInboxScope, team_member_user_keys: Vec<String>, message_scope: AgentTriggerMessageScope, id: Option<Option<String>>) -> Self {
        Self::IncomingMessage { id, inbox_scope, team_member_user_keys: Some(team_member_user_keys), message_scope, id }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }

    pub fn get_id(&self) -> &Option<String> {
        match self {
                    Self::BoxUpdated { id, .. } => id,
                    Self::BoxAssignmentChanged { id, .. } => id,
                    Self::MentionedInComment { id, .. } => id,
                    Self::BoxCreated { id, .. } => id,
                    Self::BoxStageChanged { id, .. } => id,
                    Self::Schedule { id, .. } => id,
                    Self::Webhook { id, .. } => id,
                    Self::IncomingMessage { id, .. } => id,
                    Self::__Unknown(_) => panic!("get_id() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }
}
