pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Basic details and output of an agent run.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentRunBrief {
    /// Identifier of the agent run.
    #[serde(default)]
    pub id: String,
    /// Key of the agent user.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Key of the box the agent operated on.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// State of the agent run.
    #[serde(default)]
    pub state: String,
    /// Elapsed run duration in seconds; zero while running.
    #[serde(rename = "durationSeconds")]
    #[serde(default)]
    pub duration_seconds: i64,
    /// Output reported by the run, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<AgentRunOutput>,
}

impl AgentRunBrief {
    pub fn builder() -> AgentRunBriefBuilder {
        <AgentRunBriefBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentRunBriefBuilder {
    id: Option<String>,
    agent_user_key: Option<String>,
    box_key: Option<String>,
    state: Option<String>,
    duration_seconds: Option<i64>,
    output: Option<AgentRunOutput>,
}

impl AgentRunBriefBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn agent_user_key(mut self, value: impl Into<String>) -> Self {
        self.agent_user_key = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn duration_seconds(mut self, value: i64) -> Self {
        self.duration_seconds = Some(value);
        self
    }

    pub fn output(mut self, value: AgentRunOutput) -> Self {
        self.output = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentRunBrief`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgentRunBriefBuilder::id)
    /// - [`agent_user_key`](AgentRunBriefBuilder::agent_user_key)
    /// - [`box_key`](AgentRunBriefBuilder::box_key)
    /// - [`state`](AgentRunBriefBuilder::state)
    /// - [`duration_seconds`](AgentRunBriefBuilder::duration_seconds)
    pub fn build(self) -> Result<AgentRunBrief, BuildError> {
        Ok(AgentRunBrief {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            duration_seconds: self.duration_seconds.ok_or_else(|| BuildError::missing_field("duration_seconds"))?,
            output: self.output,
        })
    }
}
