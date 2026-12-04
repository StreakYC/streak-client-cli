pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A list of TrendingBox(s).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TrendingBoxListResponse {
    /// The TrendingBox(s) returned by this response.
    #[serde(default)]
    pub results: Vec<TrendingBox>,
}

impl TrendingBoxListResponse {
    pub fn builder() -> TrendingBoxListResponseBuilder {
        <TrendingBoxListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TrendingBoxListResponseBuilder {
    results: Option<Vec<TrendingBox>>,
}

impl TrendingBoxListResponseBuilder {
    pub fn results(mut self, value: Vec<TrendingBox>) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TrendingBoxListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](TrendingBoxListResponseBuilder::results)
    pub fn build(self) -> Result<TrendingBoxListResponse, BuildError> {
        Ok(TrendingBoxListResponse {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
