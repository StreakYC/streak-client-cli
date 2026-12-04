pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of Pipeline(s), with an optional continuation cursor.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PipelineListResponseWithPaging {
    /// Whether another page is available. A page can be empty after permission filtering even when this is true.
    #[serde(rename = "hasNextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_next_page: Option<bool>,
    /// The Pipeline(s) returned by this response, in result order.
    #[serde(default)]
    pub results: Vec<Pipeline>,
    /// Continuation cursor for endpoints that use cursor pagination. Pass it as cursor to request the next page. Omitted for page-number pagination and when no continuation cursor remains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl PipelineListResponseWithPaging {
    pub fn builder() -> PipelineListResponseWithPagingBuilder {
        <PipelineListResponseWithPagingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PipelineListResponseWithPagingBuilder {
    has_next_page: Option<bool>,
    results: Option<Vec<Pipeline>>,
    cursor: Option<String>,
}

impl PipelineListResponseWithPagingBuilder {
    pub fn has_next_page(mut self, value: bool) -> Self {
        self.has_next_page = Some(value);
        self
    }

    pub fn results(mut self, value: Vec<Pipeline>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PipelineListResponseWithPaging`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](PipelineListResponseWithPagingBuilder::results)
    pub fn build(self) -> Result<PipelineListResponseWithPaging, BuildError> {
        Ok(PipelineListResponseWithPaging {
            has_next_page: self.has_next_page,
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
            cursor: self.cursor,
        })
    }
}
