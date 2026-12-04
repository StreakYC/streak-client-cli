pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for listContactBoxes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListContactBoxesQueryRequest {
    /// Cursor returned by the previous response. Omit or leave empty to start from the beginning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl ListContactBoxesQueryRequest {
    pub fn builder() -> ListContactBoxesQueryRequestBuilder {
        <ListContactBoxesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListContactBoxesQueryRequestBuilder {
    cursor: Option<String>,
}

impl ListContactBoxesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListContactBoxesQueryRequest`].
    pub fn build(self) -> Result<ListContactBoxesQueryRequest, BuildError> {
        Ok(ListContactBoxesQueryRequest {
            cursor: self.cursor,
        })
    }
}

