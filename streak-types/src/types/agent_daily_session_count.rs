pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Session count for one calendar day.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentDailySessionCount {
    /// The day, as an ISO-8601 date such as 2026-08-12.
    #[serde(default)]
    pub date: String,
    /// Number of sessions that day.
    #[serde(default)]
    pub count: i64,
}

impl AgentDailySessionCount {
    pub fn builder() -> AgentDailySessionCountBuilder {
        <AgentDailySessionCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentDailySessionCountBuilder {
    date: Option<String>,
    count: Option<i64>,
}

impl AgentDailySessionCountBuilder {
    pub fn date(mut self, value: impl Into<String>) -> Self {
        self.date = Some(value.into());
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentDailySessionCount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](AgentDailySessionCountBuilder::date)
    /// - [`count`](AgentDailySessionCountBuilder::count)
    pub fn build(self) -> Result<AgentDailySessionCount, BuildError> {
        Ok(AgentDailySessionCount {
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            count: self.count.ok_or_else(|| BuildError::missing_field("count"))?,
        })
    }
}
