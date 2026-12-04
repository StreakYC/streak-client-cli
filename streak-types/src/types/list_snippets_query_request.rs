pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listSnippets
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSnippetsQueryRequest {
    /// Text to find in snippet names or shortcuts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Number of items to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Zero-based page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl ListSnippetsQueryRequest {
    pub fn builder() -> ListSnippetsQueryRequestBuilder {
        <ListSnippetsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSnippetsQueryRequestBuilder {
    query: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl ListSnippetsQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSnippetsQueryRequest`].
    pub fn build(self) -> Result<ListSnippetsQueryRequest, BuildError> {
        Ok(ListSnippetsQueryRequest {
            query: self.query,
            limit: self.limit,
            page: self.page,
        })
    }
}

