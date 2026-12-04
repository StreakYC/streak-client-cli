pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A custom field key and its current value.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxField {
    /// Key of the custom field.
    #[serde(default)]
    pub key: String,
    /// Current field value. Unset values are omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<BoxFieldValue>,
}

impl BoxField {
    pub fn builder() -> BoxFieldBuilder {
        <BoxFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxFieldBuilder {
    key: Option<String>,
    value: Option<BoxFieldValue>,
}

impl BoxFieldBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn value(mut self, value: BoxFieldValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](BoxFieldBuilder::key)
    pub fn build(self) -> Result<BoxField, BuildError> {
        Ok(BoxField {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            value: self.value,
        })
    }
}
