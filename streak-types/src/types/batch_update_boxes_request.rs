pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Request for batchUpdateBoxes (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BatchUpdateBoxesRequest {
    /// Override blocking box validation rules when the current user has permission.
    #[serde(rename = "overrideValidator")]
    #[serde(skip)]
    pub override_validator: Option<bool>,
    #[serde(default)]
    pub body: Vec<BoxBatchUpdateBody>,
}

impl BatchUpdateBoxesRequest {
    pub fn builder() -> BatchUpdateBoxesRequestBuilder {
        <BatchUpdateBoxesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BatchUpdateBoxesRequestBuilder {
    override_validator: Option<bool>,
    body: Option<Vec<BoxBatchUpdateBody>>,
}

impl BatchUpdateBoxesRequestBuilder {
    pub fn override_validator(mut self, value: bool) -> Self {
        self.override_validator = Some(value);
        self
    }

    pub fn body(mut self, value: Vec<BoxBatchUpdateBody>) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BatchUpdateBoxesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](BatchUpdateBoxesRequestBuilder::body)
    pub fn build(self) -> Result<BatchUpdateBoxesRequest, BuildError> {
        Ok(BatchUpdateBoxesRequest {
            override_validator: self.override_validator,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}

