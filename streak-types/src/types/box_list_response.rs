pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A list of Box(s).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxListResponse {
    /// The Box(s) returned by this response.
    #[serde(default)]
    pub results: Vec<Box_>,
}

impl BoxListResponse {
    pub fn builder() -> BoxListResponseBuilder {
        <BoxListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxListResponseBuilder {
    results: Option<Vec<Box_>>,
}

impl BoxListResponseBuilder {
    pub fn results(mut self, value: Vec<Box_>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](BoxListResponseBuilder::results)
    pub fn build(self) -> Result<BoxListResponse, BuildError> {
        Ok(BoxListResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
