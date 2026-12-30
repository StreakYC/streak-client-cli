pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentUserCreateBody {
    /// Display name to assign to the new agent user.
    #[serde(default)]
    pub name: String,
    /// Markdown playbook that controls the new agent user's behavior.
    #[serde(default)]
    pub playbook: String,
    /// MANUAL: Streak never assigns the agent. AUTOMATIC: Streak assigns the agent to every new box created in a pipeline the agent has access to. Boxes created by CSV or bulk import are excluded. Defaults to MANUAL when omitted.
    #[serde(rename = "assignmentMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignment_mode: Option<String>,
    /// Current status of the agent. Only ACTIVE agents run and may be auto-assigned to new boxes. Defaults to ACTIVE when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Avatar icon for the new agent user.
    #[serde(rename = "avatarIcon")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_icon: Option<ColoredIconBody>,
    /// What makes the agent run. When several triggers match one event, the agent runs once. Defaults to BOX_UPDATED and MENTIONED_IN_COMMENT when omitted, and must include both otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<AgentTriggerBody>>,
}

impl AgentUserCreateBody {
    pub fn builder() -> AgentUserCreateBodyBuilder {
        <AgentUserCreateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentUserCreateBodyBuilder {
    name: Option<String>,
    playbook: Option<String>,
    assignment_mode: Option<String>,
    status: Option<String>,
    avatar_icon: Option<ColoredIconBody>,
    triggers: Option<Vec<AgentTriggerBody>>,
}

impl AgentUserCreateBodyBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn playbook(mut self, value: impl Into<String>) -> Self {
        self.playbook = Some(value.into());
        self
    }

    pub fn assignment_mode(mut self, value: impl Into<String>) -> Self {
        self.assignment_mode = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn avatar_icon(mut self, value: ColoredIconBody) -> Self {
        self.avatar_icon = Some(value);
        self
    }

    pub fn triggers(mut self, value: Vec<AgentTriggerBody>) -> Self {
        self.triggers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentUserCreateBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](AgentUserCreateBodyBuilder::name)
    /// - [`playbook`](AgentUserCreateBodyBuilder::playbook)
    pub fn build(self) -> Result<AgentUserCreateBody, BuildError> {
        Ok(AgentUserCreateBody {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            playbook: self.playbook.ok_or_else(|| BuildError::missing_field("playbook"))?,
            assignment_mode: self.assignment_mode,
            status: self.status,
            avatar_icon: self.avatar_icon,
            triggers: self.triggers,
        })
    }
}

