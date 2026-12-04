pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Conference provider type identifier.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventConferenceSolutionKey {
    /// Google Calendar conference solution type, such as hangoutsMeet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl CalendarEventConferenceSolutionKey {
    pub fn builder() -> CalendarEventConferenceSolutionKeyBuilder {
        <CalendarEventConferenceSolutionKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventConferenceSolutionKeyBuilder {
    r#type: Option<String>,
}

impl CalendarEventConferenceSolutionKeyBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventConferenceSolutionKey`].
    pub fn build(self) -> Result<CalendarEventConferenceSolutionKey, BuildError> {
        Ok(CalendarEventConferenceSolutionKey {
            r#type: self.r#type,
        })
    }
}
