pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A subscription that delivers pipeline or team events to a URL.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebHook {
    /// Key identifying the webhook subscription.
    #[serde(default)]
    pub key: String,
    /// Event that triggers delivery.
    pub event: WebHookEvent,
    /// URL that receives webhook deliveries.
    #[serde(rename = "targetUrl")]
    #[serde(default)]
    pub target_url: String,
    /// Pipeline being watched; omitted for team subscriptions.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Team being watched; omitted for pipeline subscriptions.
    #[serde(rename = "teamKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_key: Option<String>,
    /// User who created the subscription.
    #[serde(rename = "userKey")]
    #[serde(default)]
    pub user_key: String,
    /// Optional token sent in the webhook delivery header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// When the subscription was created, in epoch milliseconds.
    #[serde(rename = "creationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_date: Option<i64>,
    /// When the subscription was last saved, in epoch milliseconds.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(default)]
    pub last_saved_timestamp: i64,
}

impl WebHook {
    pub fn builder() -> WebHookBuilder {
        <WebHookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebHookBuilder {
    key: Option<String>,
    event: Option<WebHookEvent>,
    target_url: Option<String>,
    pipeline_key: Option<String>,
    team_key: Option<String>,
    user_key: Option<String>,
    token: Option<String>,
    creation_date: Option<i64>,
    last_saved_timestamp: Option<i64>,
}

impl WebHookBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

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

    pub fn user_key(mut self, value: impl Into<String>) -> Self {
        self.user_key = Some(value.into());
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn creation_date(mut self, value: i64) -> Self {
        self.creation_date = Some(value);
        self
    }

    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebHook`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](WebHookBuilder::key)
    /// - [`event`](WebHookBuilder::event)
    /// - [`target_url`](WebHookBuilder::target_url)
    /// - [`user_key`](WebHookBuilder::user_key)
    /// - [`last_saved_timestamp`](WebHookBuilder::last_saved_timestamp)
    pub fn build(self) -> Result<WebHook, BuildError> {
        Ok(WebHook {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            event: self.event.ok_or_else(|| BuildError::missing_field("event"))?,
            target_url: self.target_url.ok_or_else(|| BuildError::missing_field("target_url"))?,
            pipeline_key: self.pipeline_key,
            team_key: self.team_key,
            user_key: self.user_key.ok_or_else(|| BuildError::missing_field("user_key"))?,
            token: self.token,
            creation_date: self.creation_date,
            last_saved_timestamp: self.last_saved_timestamp.ok_or_else(|| BuildError::missing_field("last_saved_timestamp"))?,
        })
    }
}
