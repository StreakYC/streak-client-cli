pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A draft email an external agent created on a box on behalf of a user.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SharedDraft {
    /// Key for this shared draft.
    #[serde(default)]
    pub key: String,
    /// The draft id, e.g. "r-849583726194".
    #[serde(rename = "draftId")]
    #[serde(default)]
    pub draft_id: String,
    /// The Gmail thread id the draft belongs to.
    #[serde(rename = "threadId")]
    #[serde(default)]
    pub thread_id: String,
    /// Key for the box this draft was created on.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// Key for the agent user that created this draft.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Key for the user this draft was created for.
    #[serde(rename = "forUserKey")]
    #[serde(default)]
    pub for_user_key: String,
    /// Whether the draft is a reply to an existing thread.
    #[serde(rename = "isReply")]
    #[serde(default)]
    pub is_reply: bool,
    /// Where the draft is in its lifecycle. Only a DRAFT is still live in the mailbox and reviewable. SENT and REJECTED are final; RESOLVED_UNKNOWN means Gmail could not determine whether a missing reply was sent or discarded and may later be refined by an explicit client signal. All statuses are kept for the timeline.
    pub status: Status,
    /// Draft subject, frozen when the draft was recorded. Null if the mailbox wasn't reachable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Draft snippet, frozen when the draft was recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Participants (From/To/Cc), frozen when the draft was recorded. Bcc is excluded. A draft has no send time, so each participant's sentTimestamp is null.
    #[serde(default)]
    pub participants: Vec<ThreadParticipant>,
    /// Timestamp when this draft record was created, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(default)]
    pub creation_timestamp: i64,
    /// Time the draft record was updated, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_timestamp: Option<i64>,
}

impl SharedDraft {
    pub fn builder() -> SharedDraftBuilder {
        <SharedDraftBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SharedDraftBuilder {
    key: Option<String>,
    draft_id: Option<String>,
    thread_id: Option<String>,
    box_key: Option<String>,
    agent_user_key: Option<String>,
    for_user_key: Option<String>,
    is_reply: Option<bool>,
    status: Option<Status>,
    subject: Option<String>,
    snippet: Option<String>,
    participants: Option<Vec<ThreadParticipant>>,
    creation_timestamp: Option<i64>,
    last_updated_timestamp: Option<i64>,
}

impl SharedDraftBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn draft_id(mut self, value: impl Into<String>) -> Self {
        self.draft_id = Some(value.into());
        self
    }

    pub fn thread_id(mut self, value: impl Into<String>) -> Self {
        self.thread_id = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn agent_user_key(mut self, value: impl Into<String>) -> Self {
        self.agent_user_key = Some(value.into());
        self
    }

    pub fn for_user_key(mut self, value: impl Into<String>) -> Self {
        self.for_user_key = Some(value.into());
        self
    }

    pub fn is_reply(mut self, value: bool) -> Self {
        self.is_reply = Some(value);
        self
    }

    pub fn status(mut self, value: Status) -> Self {
        self.status = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn snippet(mut self, value: impl Into<String>) -> Self {
        self.snippet = Some(value.into());
        self
    }

    pub fn participants(mut self, value: Vec<ThreadParticipant>) -> Self {
        self.participants = Some(value);
        self
    }

    pub fn creation_timestamp(mut self, value: i64) -> Self {
        self.creation_timestamp = Some(value);
        self
    }

    pub fn last_updated_timestamp(mut self, value: i64) -> Self {
        self.last_updated_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SharedDraft`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](SharedDraftBuilder::key)
    /// - [`draft_id`](SharedDraftBuilder::draft_id)
    /// - [`thread_id`](SharedDraftBuilder::thread_id)
    /// - [`box_key`](SharedDraftBuilder::box_key)
    /// - [`agent_user_key`](SharedDraftBuilder::agent_user_key)
    /// - [`for_user_key`](SharedDraftBuilder::for_user_key)
    /// - [`is_reply`](SharedDraftBuilder::is_reply)
    /// - [`status`](SharedDraftBuilder::status)
    /// - [`participants`](SharedDraftBuilder::participants)
    /// - [`creation_timestamp`](SharedDraftBuilder::creation_timestamp)
    pub fn build(self) -> Result<SharedDraft, BuildError> {
        Ok(SharedDraft {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            draft_id: self.draft_id.ok_or_else(|| BuildError::missing_field("draft_id"))?,
            thread_id: self.thread_id.ok_or_else(|| BuildError::missing_field("thread_id"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            for_user_key: self.for_user_key.ok_or_else(|| BuildError::missing_field("for_user_key"))?,
            is_reply: self.is_reply.ok_or_else(|| BuildError::missing_field("is_reply"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            subject: self.subject,
            snippet: self.snippet,
            participants: self.participants.ok_or_else(|| BuildError::missing_field("participants"))?,
            creation_timestamp: self.creation_timestamp.ok_or_else(|| BuildError::missing_field("creation_timestamp"))?,
            last_updated_timestamp: self.last_updated_timestamp,
        })
    }
}
