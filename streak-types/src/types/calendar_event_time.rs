pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An all-day date or timed event timestamp. Exactly one field is supplied.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventTime {
    /// All-day event date in YYYY-MM-DD format. Omitted for timed events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Timed event instant as an ISO 8601 UTC timestamp. Omitted for all-day events.
    #[serde(rename = "dateTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_time: Option<String>,
}

impl CalendarEventTime {
    pub fn builder() -> CalendarEventTimeBuilder {
        <CalendarEventTimeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventTimeBuilder {
    date: Option<String>,
    date_time: Option<String>,
}

impl CalendarEventTimeBuilder {
    pub fn date(mut self, value: impl Into<String>) -> Self {
        self.date = Some(value.into());
        self
    }

    pub fn date_time(mut self, value: impl Into<String>) -> Self {
        self.date_time = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventTime`].
    pub fn build(self) -> Result<CalendarEventTime, BuildError> {
        Ok(CalendarEventTime {
            date: self.date,
            date_time: self.date_time,
        })
    }
}
