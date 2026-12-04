pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getTrendingBoxes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetTrendingBoxesQueryRequest {
    /// Number of items to return. Default: 10, Maximum: 20
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetTrendingBoxesQueryRequest {
    pub fn builder() -> GetTrendingBoxesQueryRequestBuilder {
        <GetTrendingBoxesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetTrendingBoxesQueryRequestBuilder {
    limit: Option<i64>,
}

impl GetTrendingBoxesQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetTrendingBoxesQueryRequest`].
    pub fn build(self) -> Result<GetTrendingBoxesQueryRequest, BuildError> {
        Ok(GetTrendingBoxesQueryRequest {
            limit: self.limit,
        })
    }
}

