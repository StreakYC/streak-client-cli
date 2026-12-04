pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Provider hosting an event's conference.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventConferenceSolution {
    /// Display name of the conference provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// URL of the conference provider's icon.
    #[serde(rename = "iconUri")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_uri: Option<String>,
    /// Type identifying the conference provider.
    #[serde(default)]
    pub key: CalendarEventConferenceSolutionKey,
}

impl CalendarEventConferenceSolution {
    pub fn builder() -> CalendarEventConferenceSolutionBuilder {
        <CalendarEventConferenceSolutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventConferenceSolutionBuilder {
    name: Option<String>,
    icon_uri: Option<String>,
    key: Option<CalendarEventConferenceSolutionKey>,
}

impl CalendarEventConferenceSolutionBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn icon_uri(mut self, value: impl Into<String>) -> Self {
        self.icon_uri = Some(value.into());
        self
    }

    pub fn key(mut self, value: CalendarEventConferenceSolutionKey) -> Self {
        self.key = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventConferenceSolution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](CalendarEventConferenceSolutionBuilder::key)
    pub fn build(self) -> Result<CalendarEventConferenceSolution, BuildError> {
        Ok(CalendarEventConferenceSolution {
            name: self.name,
            icon_uri: self.icon_uri,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
        })
    }
}
