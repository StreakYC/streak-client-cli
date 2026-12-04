pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A synced Google Calendar event linked to a box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventTimeline {
    /// Opaque identifier of the event or recurring occurrence on the timeline.
    #[serde(default)]
    pub key: String,
    /// Key of the box containing this event.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// Key of the user whose calendar supplied this event.
    #[serde(rename = "creatorKey")]
    #[serde(default)]
    pub creator_key: String,
    /// Whether this occurrence is marked as a no-show on the box.
    #[serde(rename = "isNoShow")]
    #[serde(default)]
    pub is_no_show: bool,
    /// Summary of Gemini meeting notes, when available.
    #[serde(rename = "geminiNotesSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_notes_summary: Option<String>,
    /// Synced Google Calendar event details. For a recurring series, the outer timelineDate identifies the occurrence.
    #[serde(rename = "googleCalendarEvent")]
    #[serde(default)]
    pub google_calendar_event: GoogleCalendarEvent,
}

impl CalendarEventTimeline {
    pub fn builder() -> CalendarEventTimelineBuilder {
        <CalendarEventTimelineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventTimelineBuilder {
    key: Option<String>,
    box_key: Option<String>,
    creator_key: Option<String>,
    is_no_show: Option<bool>,
    gemini_notes_summary: Option<String>,
    google_calendar_event: Option<GoogleCalendarEvent>,
}

impl CalendarEventTimelineBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn is_no_show(mut self, value: bool) -> Self {
        self.is_no_show = Some(value);
        self
    }

    pub fn gemini_notes_summary(mut self, value: impl Into<String>) -> Self {
        self.gemini_notes_summary = Some(value.into());
        self
    }

    pub fn google_calendar_event(mut self, value: GoogleCalendarEvent) -> Self {
        self.google_calendar_event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventTimeline`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](CalendarEventTimelineBuilder::key)
    /// - [`box_key`](CalendarEventTimelineBuilder::box_key)
    /// - [`creator_key`](CalendarEventTimelineBuilder::creator_key)
    /// - [`is_no_show`](CalendarEventTimelineBuilder::is_no_show)
    /// - [`google_calendar_event`](CalendarEventTimelineBuilder::google_calendar_event)
    pub fn build(self) -> Result<CalendarEventTimeline, BuildError> {
        Ok(CalendarEventTimeline {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            creator_key: self.creator_key.ok_or_else(|| BuildError::missing_field("creator_key"))?,
            is_no_show: self.is_no_show.ok_or_else(|| BuildError::missing_field("is_no_show"))?,
            gemini_notes_summary: self.gemini_notes_summary,
            google_calendar_event: self.google_calendar_event.ok_or_else(|| BuildError::missing_field("google_calendar_event"))?,
        })
    }
}
