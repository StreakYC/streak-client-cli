pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listSnippets
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSnippetsQueryRequest {
    /// Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText.
    #[serde(rename = "includeTemplate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_template: Option<bool>,
    /// Case-insensitive text to find in names, shortcuts, subjects or visible email text. Omit to list snippets newest first.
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
    include_template: Option<bool>,
    query: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl ListSnippetsQueryRequestBuilder {
    pub fn include_template(mut self, value: bool) -> Self {
        self.include_template = Some(value);
        self
    }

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
            include_template: self.include_template,
            query: self.query,
            limit: self.limit,
            page: self.page,
        })
    }
}

