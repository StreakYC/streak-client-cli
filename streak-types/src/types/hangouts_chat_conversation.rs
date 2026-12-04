pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A Google Chat conversation linked to a box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HangoutsChatConversation {
    /// Key for the linked conversation.
    #[serde(default)]
    pub key: String,
    /// Google Chat space resource name.
    #[serde(rename = "spaceName")]
    #[serde(default)]
    pub space_name: String,
    /// Google Chat conversation resource name.
    #[serde(rename = "conversationName")]
    #[serde(default)]
    pub conversation_name: String,
    /// Timestamp when the conversation was linked, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(default)]
    pub creation_timestamp: i64,
    /// Key for the user who linked the conversation.
    #[serde(rename = "creatorKey")]
    #[serde(default)]
    pub creator_key: String,
    /// Key for the box containing the conversation.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// URL used to open the conversation in Google Chat.
    #[serde(rename = "openUrl")]
    #[serde(default)]
    pub open_url: String,
    /// Timestamp when the record was last saved, in epoch milliseconds.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_saved_timestamp: Option<i64>,
    /// Legacy last message timestamp, when available.
    #[serde(rename = "lastMessageTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_timestamp: Option<i64>,
    /// Legacy message count.
    #[serde(rename = "numMessages")]
    #[serde(default)]
    pub num_messages: i64,
    /// Legacy conversation summary, when available.
    #[serde(rename = "summaryText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_text: Option<String>,
    /// Legacy participant profile identifiers, when available.
    #[serde(rename = "googleProfileIdsParticipating")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_profile_ids_participating: Option<Vec<String>>,
}

impl HangoutsChatConversation {
    pub fn builder() -> HangoutsChatConversationBuilder {
        <HangoutsChatConversationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HangoutsChatConversationBuilder {
    key: Option<String>,
    space_name: Option<String>,
    conversation_name: Option<String>,
    creation_timestamp: Option<i64>,
    creator_key: Option<String>,
    box_key: Option<String>,
    open_url: Option<String>,
    last_saved_timestamp: Option<i64>,
    last_message_timestamp: Option<i64>,
    num_messages: Option<i64>,
    summary_text: Option<String>,
    google_profile_ids_participating: Option<Vec<String>>,
}

impl HangoutsChatConversationBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn space_name(mut self, value: impl Into<String>) -> Self {
        self.space_name = Some(value.into());
        self
    }

    pub fn conversation_name(mut self, value: impl Into<String>) -> Self {
        self.conversation_name = Some(value.into());
        self
    }

    pub fn creation_timestamp(mut self, value: i64) -> Self {
        self.creation_timestamp = Some(value);
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn open_url(mut self, value: impl Into<String>) -> Self {
        self.open_url = Some(value.into());
        self
    }

    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    pub fn last_message_timestamp(mut self, value: i64) -> Self {
        self.last_message_timestamp = Some(value);
        self
    }

    pub fn num_messages(mut self, value: i64) -> Self {
        self.num_messages = Some(value);
        self
    }

    pub fn summary_text(mut self, value: impl Into<String>) -> Self {
        self.summary_text = Some(value.into());
        self
    }

    pub fn google_profile_ids_participating(mut self, value: Vec<String>) -> Self {
        self.google_profile_ids_participating = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HangoutsChatConversation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](HangoutsChatConversationBuilder::key)
    /// - [`space_name`](HangoutsChatConversationBuilder::space_name)
    /// - [`conversation_name`](HangoutsChatConversationBuilder::conversation_name)
    /// - [`creation_timestamp`](HangoutsChatConversationBuilder::creation_timestamp)
    /// - [`creator_key`](HangoutsChatConversationBuilder::creator_key)
    /// - [`box_key`](HangoutsChatConversationBuilder::box_key)
    /// - [`open_url`](HangoutsChatConversationBuilder::open_url)
    /// - [`num_messages`](HangoutsChatConversationBuilder::num_messages)
    pub fn build(self) -> Result<HangoutsChatConversation, BuildError> {
        Ok(HangoutsChatConversation {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            space_name: self.space_name.ok_or_else(|| BuildError::missing_field("space_name"))?,
            conversation_name: self.conversation_name.ok_or_else(|| BuildError::missing_field("conversation_name"))?,
            creation_timestamp: self.creation_timestamp.ok_or_else(|| BuildError::missing_field("creation_timestamp"))?,
            creator_key: self.creator_key.ok_or_else(|| BuildError::missing_field("creator_key"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            open_url: self.open_url.ok_or_else(|| BuildError::missing_field("open_url"))?,
            last_saved_timestamp: self.last_saved_timestamp,
            last_message_timestamp: self.last_message_timestamp,
            num_messages: self.num_messages.ok_or_else(|| BuildError::missing_field("num_messages"))?,
            summary_text: self.summary_text,
            google_profile_ids_participating: self.google_profile_ids_participating,
        })
    }
}
