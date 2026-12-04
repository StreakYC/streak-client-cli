pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebHookUpdateBody {
    /// New event; must remain in the same pipeline or team event family.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// New nonempty URL for webhook deliveries.
    #[serde(rename = "targetUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_url: Option<String>,
    /// New delivery token. An empty string replaces the existing token with an empty value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl WebHookUpdateBody {
    pub fn builder() -> WebHookUpdateBodyBuilder {
        <WebHookUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebHookUpdateBodyBuilder {
    event: Option<String>,
    target_url: Option<String>,
    token: Option<String>,
}

impl WebHookUpdateBodyBuilder {
    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn target_url(mut self, value: impl Into<String>) -> Self {
        self.target_url = Some(value.into());
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebHookUpdateBody`].
    pub fn build(self) -> Result<WebHookUpdateBody, BuildError> {
        Ok(WebHookUpdateBody {
            event: self.event,
            target_url: self.target_url,
            token: self.token,
        })
    }
}

