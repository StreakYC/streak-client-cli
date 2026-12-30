pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Stats for every agent user on a team.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentStatsResponse {
    /// One entry per agent user on the team.
    #[serde(default)]
    pub results: Vec<AgentStats>,
}

impl AgentStatsResponse {
    pub fn builder() -> AgentStatsResponseBuilder {
        <AgentStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentStatsResponseBuilder {
    results: Option<Vec<AgentStats>>,
}

impl AgentStatsResponseBuilder {
    pub fn results(mut self, value: Vec<AgentStats>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](AgentStatsResponseBuilder::results)
    pub fn build(self) -> Result<AgentStatsResponse, BuildError> {
        Ok(AgentStatsResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
