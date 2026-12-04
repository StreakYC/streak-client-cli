pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listOrganizationBoxes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListOrganizationBoxesQueryRequest {
    /// Cursor returned by the previous response. Omit or leave empty to start from the beginning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl ListOrganizationBoxesQueryRequest {
    pub fn builder() -> ListOrganizationBoxesQueryRequestBuilder {
        <ListOrganizationBoxesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListOrganizationBoxesQueryRequestBuilder {
    cursor: Option<String>,
}

impl ListOrganizationBoxesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListOrganizationBoxesQueryRequest`].
    pub fn build(self) -> Result<ListOrganizationBoxesQueryRequest, BuildError> {
        Ok(ListOrganizationBoxesQueryRequest {
            cursor: self.cursor,
        })
    }
}

