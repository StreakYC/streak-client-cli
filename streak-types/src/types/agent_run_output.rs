pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Summary and changes reported by an agent run.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentRunOutput {
    /// Summary of the run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Short summary of the run.
    #[serde(rename = "shortSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_summary: Option<String>,
    /// Whether the run changed any Streak data.
    #[serde(rename = "didMutation")]
    #[serde(default)]
    pub did_mutation: bool,
    /// Descriptions of changes made by the run.
    #[serde(default)]
    pub mutations: Vec<String>,
}

impl AgentRunOutput {
    pub fn builder() -> AgentRunOutputBuilder {
        <AgentRunOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentRunOutputBuilder {
    summary: Option<String>,
    short_summary: Option<String>,
    did_mutation: Option<bool>,
    mutations: Option<Vec<String>>,
}

impl AgentRunOutputBuilder {
    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn short_summary(mut self, value: impl Into<String>) -> Self {
        self.short_summary = Some(value.into());
        self
    }

    pub fn did_mutation(mut self, value: bool) -> Self {
        self.did_mutation = Some(value);
        self
    }

    pub fn mutations(mut self, value: Vec<String>) -> Self {
        self.mutations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentRunOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`did_mutation`](AgentRunOutputBuilder::did_mutation)
    /// - [`mutations`](AgentRunOutputBuilder::mutations)
    pub fn build(self) -> Result<AgentRunOutput, BuildError> {
        Ok(AgentRunOutput {
            summary: self.summary,
            short_summary: self.short_summary,
            did_mutation: self.did_mutation.ok_or_else(|| BuildError::missing_field("did_mutation"))?,
            mutations: self.mutations.ok_or_else(|| BuildError::missing_field("mutations"))?,
        })
    }
}
