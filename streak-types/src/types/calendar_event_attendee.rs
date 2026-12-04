pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An attendee or organizer of a Google Calendar event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventAttendee {
    /// Attendee email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Attendee display name.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// True when this attendee organizes the event; otherwise omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizer: Option<bool>,
    /// True when attendance is optional; otherwise omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// Attendee's response, such as needsAction, declined, tentative, or accepted.
    #[serde(rename = "responseStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<String>,
}

impl CalendarEventAttendee {
    pub fn builder() -> CalendarEventAttendeeBuilder {
        <CalendarEventAttendeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventAttendeeBuilder {
    email: Option<String>,
    display_name: Option<String>,
    organizer: Option<bool>,
    optional: Option<bool>,
    response_status: Option<String>,
}

impl CalendarEventAttendeeBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn organizer(mut self, value: bool) -> Self {
        self.organizer = Some(value);
        self
    }

    pub fn optional(mut self, value: bool) -> Self {
        self.optional = Some(value);
        self
    }

    pub fn response_status(mut self, value: impl Into<String>) -> Self {
        self.response_status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventAttendee`].
    pub fn build(self) -> Result<CalendarEventAttendee, BuildError> {
        Ok(CalendarEventAttendee {
            email: self.email,
            display_name: self.display_name,
            organizer: self.organizer,
            optional: self.optional,
            response_status: self.response_status,
        })
    }
}
