pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An invocation and its original trigger payload.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentInvocationDetail {
    /// Invocation ID.
    #[serde(default)]
    pub id: String,
    /// Key of the agent user.
    #[serde(rename = "agentUserKey")]
    #[serde(default)]
    pub agent_user_key: String,
    /// Whether the invocation is scheduled or assigned to a session.
    #[serde(default)]
    pub state: String,
    /// ID of the session that claimed this invocation. Null until assigned.
    #[serde(rename = "sessionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Groups related work for an agent. For a box update, this is the box key.
    #[serde(rename = "scopeId")]
    #[serde(default)]
    pub scope_id: String,
    /// EACH starts a separate session. DRAIN allows consecutive invocations in the same scope to share a session.
    #[serde(rename = "claimPolicy")]
    #[serde(default)]
    pub claim_policy: String,
    /// Time the invocation was created, in epoch milliseconds.
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: i64,
    /// Earliest time the invocation can start, in epoch milliseconds.
    #[serde(rename = "scheduledAt")]
    #[serde(default)]
    pub scheduled_at: i64,
    /// Triggers for this invocation, such as BOX_UPDATED or SCHEDULE.
    #[serde(rename = "triggerKinds")]
    #[serde(default)]
    pub trigger_kinds: Vec<String>,
    /// Reason for the invocation, if supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether the invocation was marked to skip agent processing.
    #[serde(default)]
    pub skipped: bool,
    /// Identifiers of related records that Streak recognizes, such as boxKey and commentKey. Empty if none are available.
    #[serde(default)]
    pub references: HashMap<String, String>,
    /// Original input from the trigger, excluding the separate snapshot. Null if no input was supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<HashMap<String, serde_json::Value>>,
}

impl AgentInvocationDetail {
    pub fn builder() -> AgentInvocationDetailBuilder {
        <AgentInvocationDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentInvocationDetailBuilder {
    id: Option<String>,
    agent_user_key: Option<String>,
    state: Option<String>,
    session_id: Option<String>,
    scope_id: Option<String>,
    claim_policy: Option<String>,
    created_at: Option<i64>,
    scheduled_at: Option<i64>,
    trigger_kinds: Option<Vec<String>>,
    reason: Option<String>,
    skipped: Option<bool>,
    references: Option<HashMap<String, String>>,
    payload: Option<HashMap<String, serde_json::Value>>,
}

impl AgentInvocationDetailBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn agent_user_key(mut self, value: impl Into<String>) -> Self {
        self.agent_user_key = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn session_id(mut self, value: impl Into<String>) -> Self {
        self.session_id = Some(value.into());
        self
    }

    pub fn scope_id(mut self, value: impl Into<String>) -> Self {
        self.scope_id = Some(value.into());
        self
    }

    pub fn claim_policy(mut self, value: impl Into<String>) -> Self {
        self.claim_policy = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn scheduled_at(mut self, value: i64) -> Self {
        self.scheduled_at = Some(value);
        self
    }

    pub fn trigger_kinds(mut self, value: Vec<String>) -> Self {
        self.trigger_kinds = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn skipped(mut self, value: bool) -> Self {
        self.skipped = Some(value);
        self
    }

    pub fn references(mut self, value: HashMap<String, String>) -> Self {
        self.references = Some(value);
        self
    }

    pub fn payload(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.payload = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentInvocationDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgentInvocationDetailBuilder::id)
    /// - [`agent_user_key`](AgentInvocationDetailBuilder::agent_user_key)
    /// - [`state`](AgentInvocationDetailBuilder::state)
    /// - [`scope_id`](AgentInvocationDetailBuilder::scope_id)
    /// - [`claim_policy`](AgentInvocationDetailBuilder::claim_policy)
    /// - [`created_at`](AgentInvocationDetailBuilder::created_at)
    /// - [`scheduled_at`](AgentInvocationDetailBuilder::scheduled_at)
    /// - [`trigger_kinds`](AgentInvocationDetailBuilder::trigger_kinds)
    /// - [`skipped`](AgentInvocationDetailBuilder::skipped)
    /// - [`references`](AgentInvocationDetailBuilder::references)
    pub fn build(self) -> Result<AgentInvocationDetail, BuildError> {
        Ok(AgentInvocationDetail {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            agent_user_key: self.agent_user_key.ok_or_else(|| BuildError::missing_field("agent_user_key"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            session_id: self.session_id,
            scope_id: self.scope_id.ok_or_else(|| BuildError::missing_field("scope_id"))?,
            claim_policy: self.claim_policy.ok_or_else(|| BuildError::missing_field("claim_policy"))?,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            scheduled_at: self.scheduled_at.ok_or_else(|| BuildError::missing_field("scheduled_at"))?,
            trigger_kinds: self.trigger_kinds.ok_or_else(|| BuildError::missing_field("trigger_kinds"))?,
            reason: self.reason,
            skipped: self.skipped.ok_or_else(|| BuildError::missing_field("skipped"))?,
            references: self.references.ok_or_else(|| BuildError::missing_field("references"))?,
            payload: self.payload,
        })
    }
}
