pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of sessions in the requested order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentSessionList {
    /// Sessions on this page, in the requested direction.
    #[serde(default)]
    pub results: Vec<AgentSession>,
    /// Whether more sessions follow this page.
    #[serde(rename = "hasNextPage")]
    #[serde(default)]
    pub has_next_page: bool,
    /// Pass as cursor to fetch the next page. Null on the last page.
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Pass as cursor to fetch the previous page. Null on the first page.
    #[serde(rename = "previousCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_cursor: Option<String>,
}

impl AgentSessionList {
    pub fn builder() -> AgentSessionListBuilder {
        <AgentSessionListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentSessionListBuilder {
    results: Option<Vec<AgentSession>>,
    has_next_page: Option<bool>,
    next_cursor: Option<String>,
    previous_cursor: Option<String>,
}

impl AgentSessionListBuilder {
    pub fn results(mut self, value: Vec<AgentSession>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn has_next_page(mut self, value: bool) -> Self {
        self.has_next_page = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn previous_cursor(mut self, value: impl Into<String>) -> Self {
        self.previous_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgentSessionList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](AgentSessionListBuilder::results)
    /// - [`has_next_page`](AgentSessionListBuilder::has_next_page)
    pub fn build(self) -> Result<AgentSessionList, BuildError> {
        Ok(AgentSessionList {
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
            has_next_page: self.has_next_page.ok_or_else(|| BuildError::missing_field("has_next_page"))?,
            next_cursor: self.next_cursor,
            previous_cursor: self.previous_cursor,
        })
    }
}
