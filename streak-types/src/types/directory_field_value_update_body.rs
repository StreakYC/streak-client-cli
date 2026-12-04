pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A custom text field value for a contact or organization.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DirectoryFieldValueUpdateBody {
    /// Text to store. Use an empty string to clear the text.
    #[serde(default)]
    pub value: String,
}

impl DirectoryFieldValueUpdateBody {
    pub fn builder() -> DirectoryFieldValueUpdateBodyBuilder {
        <DirectoryFieldValueUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DirectoryFieldValueUpdateBodyBuilder {
    value: Option<String>,
}

impl DirectoryFieldValueUpdateBodyBuilder {
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DirectoryFieldValueUpdateBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](DirectoryFieldValueUpdateBodyBuilder::value)
    pub fn build(self) -> Result<DirectoryFieldValueUpdateBody, BuildError> {
        Ok(DirectoryFieldValueUpdateBody {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
