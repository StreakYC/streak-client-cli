pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of Task(s), with an optional continuation cursor.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaskListResponseWithPaging {
    /// Whether another page is available. A page can be empty after permission filtering even when this is true.
    #[serde(rename = "hasNextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_next_page: Option<bool>,
    /// The Task(s) returned by this response, in result order.
    #[serde(default)]
    pub results: Vec<Task>,
    /// Continuation cursor for endpoints that use cursor pagination. Pass it as cursor to request the next page. Omitted for page-number pagination and when no continuation cursor remains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TaskListResponseWithPaging {
    pub fn builder() -> TaskListResponseWithPagingBuilder {
        <TaskListResponseWithPagingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskListResponseWithPagingBuilder {
    has_next_page: Option<bool>,
    results: Option<Vec<Task>>,
    cursor: Option<String>,
}

impl TaskListResponseWithPagingBuilder {
    pub fn has_next_page(mut self, value: bool) -> Self {
        self.has_next_page = Some(value);
        self
    }

    pub fn results(mut self, value: Vec<Task>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaskListResponseWithPaging`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](TaskListResponseWithPagingBuilder::results)
    pub fn build(self) -> Result<TaskListResponseWithPaging, BuildError> {
        Ok(TaskListResponseWithPaging {
            has_next_page: self.has_next_page,
            results: self.results.ok_or_else(|| BuildError::missing_field("results"))?,
            cursor: self.cursor,
        })
    }
}
