pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getWebHooksForTeam
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWebHooksForTeamQueryRequest {
    /// Number of items to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Zero-based page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl GetWebHooksForTeamQueryRequest {
    pub fn builder() -> GetWebHooksForTeamQueryRequestBuilder {
        <GetWebHooksForTeamQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWebHooksForTeamQueryRequestBuilder {
    limit: Option<i64>,
    page: Option<i64>,
}

impl GetWebHooksForTeamQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetWebHooksForTeamQueryRequest`].
    pub fn build(self) -> Result<GetWebHooksForTeamQueryRequest, BuildError> {
        Ok(GetWebHooksForTeamQueryRequest {
            limit: self.limit,
            page: self.page,
        })
    }
}

