pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A contact linked to a box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BoxContactLinkBody {
    /// Key of the linked contact.
    #[serde(default)]
    pub key: String,
    /// Whether this link is starred.
    #[serde(rename = "isStarred")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_starred: Option<bool>,
    /// Whether emails for this record are automatically added to the box.
    #[serde(rename = "isAutoboxed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_autoboxed: Option<bool>,
}

impl BoxContactLinkBody {
    pub fn builder() -> BoxContactLinkBodyBuilder {
        <BoxContactLinkBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxContactLinkBodyBuilder {
    key: Option<String>,
    is_starred: Option<bool>,
    is_autoboxed: Option<bool>,
}

impl BoxContactLinkBodyBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn is_starred(mut self, value: bool) -> Self {
        self.is_starred = Some(value);
        self
    }

    pub fn is_autoboxed(mut self, value: bool) -> Self {
        self.is_autoboxed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxContactLinkBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](BoxContactLinkBodyBuilder::key)
    pub fn build(self) -> Result<BoxContactLinkBody, BuildError> {
        Ok(BoxContactLinkBody {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            is_starred: self.is_starred,
            is_autoboxed: self.is_autoboxed,
        })
    }
}
