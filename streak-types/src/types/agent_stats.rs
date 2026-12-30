pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Rollup of one agent user's configuration and recent activity on a team.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentStats {
    /// Key of the agent user.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Current status of the agent.
    pub status: AgentStatus,
    /// Key of the user who created the agent.
    #[serde(rename = "creatorKey")]
    #[serde(default)]
    pub creator_key: String,
    /// How many boxes in the team's pipelines the agent is currently assigned to.
    #[serde(rename = "assignedBoxCount")]
    #[serde(default)]
    pub assigned_box_count: i64,
    /// Number of sessions in the reported window.
    #[serde(rename = "sessionCount")]
    #[serde(default)]
    pub session_count: i64,
    /// Sessions per calendar day in the reported window, oldest first. Days with no sessions are omitted.
    #[serde(rename = "dailySessionCounts")]
    #[serde(default)]
    pub daily_session_counts: Vec<AgentDailySessionCount>,
    /// Start of the agent's most recent session over its whole history, in epoch milliseconds. Null for agents without sessions.
    #[serde(rename = "mostRecentSessionTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_session_timestamp: Option<i64>,
}

impl AgentStats {
    pub fn builder() -> AgentStatsBuilder {
        <AgentStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentStatsBuilder {
    agent_user_key: Option<String>,
    status: Option<AgentStatus>,
    creator_key: Option<String>,
    assigned_box_count: Option<i64>,
    session_count: Option<i64>,
    daily_session_counts: Option<Vec<AgentDailySessionCount>>,
    most_recent_session_timestamp: Option<i64>,
}

impl AgentStatsBuilder {
    pub fn agent_user_key(mut self, value: impl Into<String>) -> Self {
        self.agent_user_key = Some(value.into());
        self
    }

    pub fn status(mut self, value: AgentStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn assigned_box_count(mut self, value: i64) -> Self {
        self.assigned_box_count = Some(value);
        self
    }

    pub fn session_count(mut self, value: i64) -> Self {
        self.session_count = Some(value);
        self
    }

    pub fn daily_session_counts(mut self, value: Vec<AgentDailySessionCount>) -> Self {
        self.daily_session_counts = Some(value);
        self
    }

    pub fn most_recent_session_timestamp(mut self, value: i64) -> Self {
        self.most_recent_session_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_user_key`](AgentStatsBuilder::agent_user_key)
    /// - [`status`](AgentStatsBuilder::status)
    /// - [`creator_key`](AgentStatsBuilder::creator_key)
    /// - [`assigned_box_count`](AgentStatsBuilder::assigned_box_count)
    /// - [`session_count`](AgentStatsBuilder::session_count)
    /// - [`daily_session_counts`](AgentStatsBuilder::daily_session_counts)
    pub fn build(self) -> Result<AgentStats, BuildError> {
        Ok(AgentStats {
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            creator_key: self.creator_key.ok_or_else(|| BuildError::missing_field("creator_key"))?,
            assigned_box_count: self.assigned_box_count.ok_or_else(|| BuildError::missing_field("assigned_box_count"))?,
            session_count: self.session_count.ok_or_else(|| BuildError::missing_field("session_count"))?,
            daily_session_counts: self.daily_session_counts.ok_or_else(|| BuildError::missing_field("daily_session_counts"))?,
            most_recent_session_timestamp: self.most_recent_session_timestamp,
        })
    }
}
