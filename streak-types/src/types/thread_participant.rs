pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An email thread participant.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThreadParticipant {
    /// Time of the message involving this participant, in epoch milliseconds.
    #[serde(rename = "sentTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent_timestamp: Option<i64>,
    /// Role of the participant in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Participant email address.
    #[serde(rename = "emailAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    /// Participant display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ThreadParticipant {
    pub fn builder() -> ThreadParticipantBuilder {
        <ThreadParticipantBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThreadParticipantBuilder {
    sent_timestamp: Option<i64>,
    role: Option<String>,
    email_address: Option<String>,
    name: Option<String>,
}

impl ThreadParticipantBuilder {
    pub fn sent_timestamp(mut self, value: i64) -> Self {
        self.sent_timestamp = Some(value);
        self
    }

    pub fn role(mut self, value: impl Into<String>) -> Self {
        self.role = Some(value.into());
        self
    }

    pub fn email_address(mut self, value: impl Into<String>) -> Self {
        self.email_address = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ThreadParticipant`].
    pub fn build(self) -> Result<ThreadParticipant, BuildError> {
        Ok(ThreadParticipant {
            sent_timestamp: self.sent_timestamp,
            role: self.role,
            email_address: self.email_address,
            name: self.name,
        })
    }
}
