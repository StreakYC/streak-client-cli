pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A list of WebHook(s).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebHookListResponse {
    /// The WebHook(s) returned by this response.
    #[serde(default)]
    pub results: Vec<WebHook>,
}

impl WebHookListResponse {
    pub fn builder() -> WebHookListResponseBuilder {
        <WebHookListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebHookListResponseBuilder {
    results: Option<Vec<WebHook>>,
}

impl WebHookListResponseBuilder {
    pub fn results(mut self, value: Vec<WebHook>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebHookListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](WebHookListResponseBuilder::results)
    pub fn build(self) -> Result<WebHookListResponse, BuildError> {
        Ok(WebHookListResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
