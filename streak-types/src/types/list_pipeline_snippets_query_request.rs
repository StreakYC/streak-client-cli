pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listPipelineSnippets
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListPipelineSnippetsQueryRequest {
    /// Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText.
    #[serde(rename = "includeTemplate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_template: Option<bool>,
    /// Number of items to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Zero-based page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl ListPipelineSnippetsQueryRequest {
    pub fn builder() -> ListPipelineSnippetsQueryRequestBuilder {
        <ListPipelineSnippetsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListPipelineSnippetsQueryRequestBuilder {
    include_template: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl ListPipelineSnippetsQueryRequestBuilder {
    pub fn include_template(mut self, value: bool) -> Self {
        self.include_template = Some(value);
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

    /// Consumes the builder and constructs a [`ListPipelineSnippetsQueryRequest`].
    pub fn build(self) -> Result<ListPipelineSnippetsQueryRequest, BuildError> {
        Ok(ListPipelineSnippetsQueryRequest {
            include_template: self.include_template,
            limit: self.limit,
            page: self.page,
        })
    }
}

