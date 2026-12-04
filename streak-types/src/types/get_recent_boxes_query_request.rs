pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getRecentBoxes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetRecentBoxesQueryRequest {
    /// Number of items to return. Default: 5, Maximum: 20
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetRecentBoxesQueryRequest {
    pub fn builder() -> GetRecentBoxesQueryRequestBuilder {
        <GetRecentBoxesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetRecentBoxesQueryRequestBuilder {
    limit: Option<i64>,
}

impl GetRecentBoxesQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetRecentBoxesQueryRequest`].
    pub fn build(self) -> Result<GetRecentBoxesQueryRequest, BuildError> {
        Ok(GetRecentBoxesQueryRequest {
            limit: self.limit,
        })
    }
}

