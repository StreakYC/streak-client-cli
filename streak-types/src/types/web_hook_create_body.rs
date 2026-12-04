pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A webhook subscription for one pipeline or team.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebHookCreateBody {
    /// Event to subscribe to. Contact and organization events require a team; other events require a pipeline.
    pub event: WebHookEvent,
    /// Nonempty URL that receives webhook deliveries.
    #[serde(rename = "targetUrl")]
    #[serde(default)]
    pub target_url: String,
    /// Pipeline to watch. Must match the pipeline in the URL when one is provided.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Team to watch. Must match the team in the URL when one is provided.
    #[serde(rename = "teamKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_key: Option<String>,
    /// Optional token to send in the webhook delivery header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl WebHookCreateBody {
    pub fn builder() -> WebHookCreateBodyBuilder {
        <WebHookCreateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebHookCreateBodyBuilder {
    event: Option<WebHookEvent>,
    target_url: Option<String>,
    pipeline_key: Option<String>,
    team_key: Option<String>,
    token: Option<String>,
}

impl WebHookCreateBodyBuilder {
    pub fn event(mut self, value: WebHookEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn target_url(mut self, value: impl Into<String>) -> Self {
        self.target_url = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn team_key(mut self, value: impl Into<String>) -> Self {
        self.team_key = Some(value.into());
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebHookCreateBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event`](WebHookCreateBodyBuilder::event)
    /// - [`target_url`](WebHookCreateBodyBuilder::target_url)
    pub fn build(self) -> Result<WebHookCreateBody, BuildError> {
        Ok(WebHookCreateBody {
            event: self.event.ok_or_else(|| BuildError::missing_field("event"))?,
            target_url: self.target_url.ok_or_else(|| BuildError::missing_field("target_url"))?,
            pipeline_key: self.pipeline_key,
            team_key: self.team_key,
            token: self.token,
        })
    }
}
