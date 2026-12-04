pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A calendar event an external agent created on a box on behalf of a user.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SharedCalendarEvent {
    /// Key for this shared calendar event.
    #[serde(default)]
    pub key: String,
    /// Timestamp when the event record was updated, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(default)]
    pub last_updated_timestamp: i64,
    /// The Google Calendar event id.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    /// The calendar the event was created on, e.g. "primary".
    #[serde(rename = "calendarId")]
    #[serde(default)]
    pub calendar_id: String,
    /// Key for the box this event was created on.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// Key for the agent user that created this event.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Key for the user whose calendar the event was created on.
    #[serde(rename = "forUserKey")]
    #[serde(default)]
    pub for_user_key: String,
    /// Email address of the contact the meeting is intended for.
    #[serde(rename = "contactEmail")]
    #[serde(default)]
    pub contact_email: String,
    /// Timestamp when this event record was created, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(default)]
    pub creation_timestamp: i64,
}

impl SharedCalendarEvent {
    pub fn builder() -> SharedCalendarEventBuilder {
        <SharedCalendarEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SharedCalendarEventBuilder {
    key: Option<String>,
    last_updated_timestamp: Option<i64>,
    event_id: Option<String>,
    calendar_id: Option<String>,
    box_key: Option<String>,
    agent_user_key: Option<String>,
    for_user_key: Option<String>,
    contact_email: Option<String>,
    creation_timestamp: Option<i64>,
}

impl SharedCalendarEventBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn last_updated_timestamp(mut self, value: i64) -> Self {
        self.last_updated_timestamp = Some(value);
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn calendar_id(mut self, value: impl Into<String>) -> Self {
        self.calendar_id = Some(value.into());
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

    pub fn contact_email(mut self, value: impl Into<String>) -> Self {
        self.contact_email = Some(value.into());
        self
    }

    pub fn creation_timestamp(mut self, value: i64) -> Self {
        self.creation_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SharedCalendarEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](SharedCalendarEventBuilder::key)
    /// - [`last_updated_timestamp`](SharedCalendarEventBuilder::last_updated_timestamp)
    /// - [`event_id`](SharedCalendarEventBuilder::event_id)
    /// - [`calendar_id`](SharedCalendarEventBuilder::calendar_id)
    /// - [`box_key`](SharedCalendarEventBuilder::box_key)
    /// - [`agent_user_key`](SharedCalendarEventBuilder::agent_user_key)
    /// - [`for_user_key`](SharedCalendarEventBuilder::for_user_key)
    /// - [`contact_email`](SharedCalendarEventBuilder::contact_email)
    /// - [`creation_timestamp`](SharedCalendarEventBuilder::creation_timestamp)
    pub fn build(self) -> Result<SharedCalendarEvent, BuildError> {
        Ok(SharedCalendarEvent {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            last_updated_timestamp: self.last_updated_timestamp.ok_or_else(|| BuildError::missing_field("last_updated_timestamp"))?,
            event_id: self.event_id.ok_or_else(|| BuildError::missing_field("event_id"))?,
            calendar_id: self.calendar_id.ok_or_else(|| BuildError::missing_field("calendar_id"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            for_user_key: self.for_user_key.ok_or_else(|| BuildError::missing_field("for_user_key"))?,
            contact_email: self.contact_email.ok_or_else(|| BuildError::missing_field("contact_email"))?,
            creation_timestamp: self.creation_timestamp.ok_or_else(|| BuildError::missing_field("creation_timestamp"))?,
        })
    }
}
