pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listBoxes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListBoxesQueryRequest {
    /// Only return boxes assigned to this user. Assigned-only access always limits results to the current user.
    #[serde(rename = "assignedToKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned_to_key: Option<String>,
    /// Sort order; defaults to creationTimestamp.
    #[serde(rename = "sortBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<ListBoxesRequestSortBy>,
    /// Only return boxes in this stage.
    #[serde(rename = "stageKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_key: Option<String>,
    /// Number of items to return. Maximum: 1000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Zero-based page number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl ListBoxesQueryRequest {
    pub fn builder() -> ListBoxesQueryRequestBuilder {
        <ListBoxesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListBoxesQueryRequestBuilder {
    assigned_to_key: Option<String>,
    sort_by: Option<ListBoxesRequestSortBy>,
    stage_key: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl ListBoxesQueryRequestBuilder {
    pub fn assigned_to_key(mut self, value: impl Into<String>) -> Self {
        self.assigned_to_key = Some(value.into());
        self
    }

    pub fn sort_by(mut self, value: ListBoxesRequestSortBy) -> Self {
        self.sort_by = Some(value);
        self
    }

    pub fn stage_key(mut self, value: impl Into<String>) -> Self {
        self.stage_key = Some(value.into());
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

    /// Consumes the builder and constructs a [`ListBoxesQueryRequest`].
    pub fn build(self) -> Result<ListBoxesQueryRequest, BuildError> {
        Ok(ListBoxesQueryRequest {
            assigned_to_key: self.assigned_to_key,
            sort_by: self.sort_by,
            stage_key: self.stage_key,
            limit: self.limit,
            page: self.page,
        })
    }
}

