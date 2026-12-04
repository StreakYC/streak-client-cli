pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A custom field key and its new value.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxFieldBatchUpdateBody {
    /// Key of the custom field.
    #[serde(default)]
    pub key: String,
    /// Field value. Omit or use null to clear the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<BoxFieldBatchUpdateBodyValue>,
}

impl BoxFieldBatchUpdateBody {
    pub fn builder() -> BoxFieldBatchUpdateBodyBuilder {
        <BoxFieldBatchUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxFieldBatchUpdateBodyBuilder {
    key: Option<String>,
    value: Option<BoxFieldBatchUpdateBodyValue>,
}

impl BoxFieldBatchUpdateBodyBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn value(mut self, value: BoxFieldBatchUpdateBodyValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxFieldBatchUpdateBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](BoxFieldBatchUpdateBodyBuilder::key)
    pub fn build(self) -> Result<BoxFieldBatchUpdateBody, BuildError> {
        Ok(BoxFieldBatchUpdateBody {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            value: self.value,
        })
    }
}
