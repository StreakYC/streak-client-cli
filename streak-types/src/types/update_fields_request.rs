pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Request for updateFields (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateFieldsRequest {
    /// Override blocking box validation rules when the current user has permission.
    #[serde(rename = "overrideValidator")]
    #[serde(skip)]
    pub override_validator: Option<bool>,
    #[serde(default)]
    pub body: Vec<BoxFieldBatchUpdateBody>,
}

impl UpdateFieldsRequest {
    pub fn builder() -> UpdateFieldsRequestBuilder {
        <UpdateFieldsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateFieldsRequestBuilder {
    override_validator: Option<bool>,
    body: Option<Vec<BoxFieldBatchUpdateBody>>,
}

impl UpdateFieldsRequestBuilder {
    pub fn override_validator(mut self, value: bool) -> Self {
        self.override_validator = Some(value);
        self
    }

    pub fn body(mut self, value: Vec<BoxFieldBatchUpdateBody>) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateFieldsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](UpdateFieldsRequestBuilder::body)
    pub fn build(self) -> Result<UpdateFieldsRequest, BuildError> {
        Ok(UpdateFieldsRequest {
            override_validator: self.override_validator,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}

