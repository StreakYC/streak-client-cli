pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A session with its invocation inputs, full output and transcript.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentSessionDetail {
    /// Session ID.
    #[serde(default)]
    pub id: String,
    /// Key of the agent user.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Groups related work for an agent. For a box update, this is the box key.
    #[serde(rename = "scopeId")]
    #[serde(default)]
    pub scope_id: String,
    /// Session state. Possible values are running, succeeded, failed and skipped.
    #[serde(default)]
    pub state: String,
    /// Session start time in epoch milliseconds.
    #[serde(rename = "startedAt")]
    #[serde(default)]
    pub started_at: i64,
    /// Session end time in epoch milliseconds. Null while the session is running.
    #[serde(rename = "endedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<i64>,
    /// Elapsed time in milliseconds. Zero until the session ends.
    #[serde(rename = "durationMs")]
    #[serde(default)]
    pub duration_ms: i64,
    /// All invocations assigned to this session, oldest first. Repeated triggers are included.
    #[serde(default)]
    pub invocations: Vec<AgentInvocationDetail>,
    /// Subject chosen by the agent. Null if the agent did not provide one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Brief summary for lists and timelines. Null until the agent reports one.
    #[serde(rename = "shortSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_summary: Option<String>,
    /// Number of changes reported by the agent. Null when no changes list was reported.
    #[serde(rename = "mutationCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutation_count: Option<i64>,
    /// Full session summary. Null until the agent reports one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Changes reported by the agent. Empty if none were made and null if no list was reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mutations: Option<Vec<String>>,
    /// Transcript entries in order, with each tool call and its output combined. Empty if no transcript is available.
    #[serde(default)]
    pub transcript: Vec<AgentSessionTranscriptEntry>,
}

impl AgentSessionDetail {
    pub fn builder() -> AgentSessionDetailBuilder {
        <AgentSessionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentSessionDetailBuilder {
    id: Option<String>,
    agent_user_key: Option<String>,
    scope_id: Option<String>,
    state: Option<String>,
    started_at: Option<i64>,
    ended_at: Option<i64>,
    duration_ms: Option<i64>,
    invocations: Option<Vec<AgentInvocationDetail>>,
    subject: Option<String>,
    short_summary: Option<String>,
    mutation_count: Option<i64>,
    summary: Option<String>,
    mutations: Option<Vec<String>>,
    transcript: Option<Vec<AgentSessionTranscriptEntry>>,
}

impl AgentSessionDetailBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn agent_user_key(mut self, value: impl Into<String>) -> Self {
        self.agent_user_key = Some(value.into());
        self
    }

    pub fn scope_id(mut self, value: impl Into<String>) -> Self {
        self.scope_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn started_at(mut self, value: i64) -> Self {
        self.started_at = Some(value);
        self
    }

    pub fn ended_at(mut self, value: i64) -> Self {
        self.ended_at = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn invocations(mut self, value: Vec<AgentInvocationDetail>) -> Self {
        self.invocations = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn short_summary(mut self, value: impl Into<String>) -> Self {
        self.short_summary = Some(value.into());
        self
    }

    pub fn mutation_count(mut self, value: i64) -> Self {
        self.mutation_count = Some(value);
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn mutations(mut self, value: Vec<String>) -> Self {
        self.mutations = Some(value);
        self
    }

    pub fn transcript(mut self, value: Vec<AgentSessionTranscriptEntry>) -> Self {
        self.transcript = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentSessionDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgentSessionDetailBuilder::id)
    /// - [`agent_user_key`](AgentSessionDetailBuilder::agent_user_key)
    /// - [`scope_id`](AgentSessionDetailBuilder::scope_id)
    /// - [`state`](AgentSessionDetailBuilder::state)
    /// - [`started_at`](AgentSessionDetailBuilder::started_at)
    /// - [`duration_ms`](AgentSessionDetailBuilder::duration_ms)
    /// - [`invocations`](AgentSessionDetailBuilder::invocations)
    /// - [`transcript`](AgentSessionDetailBuilder::transcript)
    pub fn build(self) -> Result<AgentSessionDetail, BuildError> {
        Ok(AgentSessionDetail {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            scope_id: self.scope_id.ok_or_else(|| BuildError::missing_field("scope_id"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            started_at: self.started_at.ok_or_else(|| BuildError::missing_field("started_at"))?,
            ended_at: self.ended_at,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            invocations: self.invocations.ok_or_else(|| BuildError::missing_field("invocations"))?,
            subject: self.subject,
            short_summary: self.short_summary,
            mutation_count: self.mutation_count,
            summary: self.summary,
            mutations: self.mutations,
            transcript: self.transcript.ok_or_else(|| BuildError::missing_field("transcript"))?,
        })
    }
}
