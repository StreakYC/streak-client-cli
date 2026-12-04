pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Conference provider and ways to join an event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventConferenceData {
    /// Conference identifier supplied by the provider.
    #[serde(rename = "conferenceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_id: Option<String>,
    /// Conference provider, when its type is available.
    #[serde(rename = "conferenceSolution")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conference_solution: Option<CalendarEventConferenceSolution>,
    /// Ways to join the conference, such as video or telephone.
    #[serde(rename = "entryPoints")]
    #[serde(default)]
    pub entry_points: Vec<CalendarEventConferenceEntryPoint>,
    /// Additional conference instructions supplied by Google Calendar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl CalendarEventConferenceData {
    pub fn builder() -> CalendarEventConferenceDataBuilder {
        <CalendarEventConferenceDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventConferenceDataBuilder {
    conference_id: Option<String>,
    conference_solution: Option<CalendarEventConferenceSolution>,
    entry_points: Option<Vec<CalendarEventConferenceEntryPoint>>,
    notes: Option<String>,
}

impl CalendarEventConferenceDataBuilder {
    pub fn conference_id(mut self, value: impl Into<String>) -> Self {
        self.conference_id = Some(value.into());
        self
    }

    pub fn conference_solution(mut self, value: CalendarEventConferenceSolution) -> Self {
        self.conference_solution = Some(value);
        self
    }

    pub fn entry_points(mut self, value: Vec<CalendarEventConferenceEntryPoint>) -> Self {
        self.entry_points = Some(value);
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventConferenceData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`entry_points`](CalendarEventConferenceDataBuilder::entry_points)
    pub fn build(self) -> Result<CalendarEventConferenceData, BuildError> {
        Ok(CalendarEventConferenceData {
            conference_id: self.conference_id,
            conference_solution: self.conference_solution,
            entry_points: self.entry_points.ok_or_else(|| BuildError::missing_field("entry_points"))?,
            notes: self.notes,
        })
    }
}
