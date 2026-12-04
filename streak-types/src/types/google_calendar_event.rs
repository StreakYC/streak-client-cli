pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Google Calendar event details available on a box timeline.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GoogleCalendarEvent {
    /// Google Calendar event identifier.
    #[serde(default)]
    pub id: String,
    /// iCalendar identifier shared by attendees' copies of the same event.
    #[serde(rename = "iCalUID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub i_cal_uid: Option<String>,
    /// Event title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Event description, limited to 4096 characters when synced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Event location.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Google Calendar event status, such as confirmed, tentative, or cancelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// URL for opening the event in Google Calendar.
    #[serde(rename = "htmlLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_link: Option<String>,
    /// Google Meet URL associated with the event.
    #[serde(rename = "hangoutLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hangout_link: Option<String>,
    /// Conference provider and joining details.
    #[serde(rename = "conferenceData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_data: Option<CalendarEventConferenceData>,
    /// Recurrence rules and dates for a series, in iCalendar format. Omitted when the event has no recurrence rules.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<Vec<String>>,
    /// Google event identifier of the parent series for a modified occurrence.
    #[serde(rename = "recurringEventId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurring_event_id: Option<String>,
    /// Start of the stored Google event. For a recurring series, this is the series start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<CalendarEventTime>,
    /// End of the stored Google event. For a recurring series, this is the end of its initial event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<CalendarEventTime>,
    /// Attendees included in the synced event.
    #[serde(default)]
    pub attendees: Vec<CalendarEventAttendee>,
    /// Event organizer, when their email address is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizer: Option<CalendarEventAttendee>,
    /// Files attached to the event, such as recordings or transcripts.
    #[serde(default)]
    pub attachments: Vec<CalendarEventAttachment>,
    /// Time Google last updated the event, as an ISO 8601 UTC timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
}

impl GoogleCalendarEvent {
    pub fn builder() -> GoogleCalendarEventBuilder {
        <GoogleCalendarEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GoogleCalendarEventBuilder {
    id: Option<String>,
    i_cal_uid: Option<String>,
    summary: Option<String>,
    description: Option<String>,
    location: Option<String>,
    status: Option<String>,
    html_link: Option<String>,
    hangout_link: Option<String>,
    conference_data: Option<CalendarEventConferenceData>,
    recurrence: Option<Vec<String>>,
    recurring_event_id: Option<String>,
    start: Option<CalendarEventTime>,
    end: Option<CalendarEventTime>,
    attendees: Option<Vec<CalendarEventAttendee>>,
    organizer: Option<CalendarEventAttendee>,
    attachments: Option<Vec<CalendarEventAttachment>>,
    updated: Option<String>,
}

impl GoogleCalendarEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn i_cal_uid(mut self, value: impl Into<String>) -> Self {
        self.i_cal_uid = Some(value.into());
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn html_link(mut self, value: impl Into<String>) -> Self {
        self.html_link = Some(value.into());
        self
    }

    pub fn hangout_link(mut self, value: impl Into<String>) -> Self {
        self.hangout_link = Some(value.into());
        self
    }

    pub fn conference_data(mut self, value: CalendarEventConferenceData) -> Self {
        self.conference_data = Some(value);
        self
    }

    pub fn recurrence(mut self, value: Vec<String>) -> Self {
        self.recurrence = Some(value);
        self
    }

    pub fn recurring_event_id(mut self, value: impl Into<String>) -> Self {
        self.recurring_event_id = Some(value.into());
        self
    }

    pub fn start(mut self, value: CalendarEventTime) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: CalendarEventTime) -> Self {
        self.end = Some(value);
        self
    }

    pub fn attendees(mut self, value: Vec<CalendarEventAttendee>) -> Self {
        self.attendees = Some(value);
        self
    }

    pub fn organizer(mut self, value: CalendarEventAttendee) -> Self {
        self.organizer = Some(value);
        self
    }

    pub fn attachments(mut self, value: Vec<CalendarEventAttachment>) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn updated(mut self, value: impl Into<String>) -> Self {
        self.updated = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GoogleCalendarEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GoogleCalendarEventBuilder::id)
    /// - [`attendees`](GoogleCalendarEventBuilder::attendees)
    /// - [`attachments`](GoogleCalendarEventBuilder::attachments)
    pub fn build(self) -> Result<GoogleCalendarEvent, BuildError> {
        Ok(GoogleCalendarEvent {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            i_cal_uid: self.i_cal_uid,
            summary: self.summary,
            description: self.description,
            location: self.location,
            status: self.status,
            html_link: self.html_link,
            hangout_link: self.hangout_link,
            conference_data: self.conference_data,
            recurrence: self.recurrence,
            recurring_event_id: self.recurring_event_id,
            start: self.start,
            end: self.end,
            attendees: self.attendees.ok_or_else(|| BuildError::missing_field("attendees"))?,
            organizer: self.organizer,
            attachments: self.attachments.ok_or_else(|| BuildError::missing_field("attachments"))?,
            updated: self.updated,
        })
    }
}
