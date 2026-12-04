pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A contact or organization linked to a box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BoxOrganizationsItem {
    /// Key of the linked contact or organization.
    #[serde(default)]
    pub key: String,
    /// Whether this linked record is starred.
    #[serde(rename = "isStarred")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_starred: Option<bool>,
    /// Whether this record was linked automatically.
    #[serde(rename = "isAutoboxed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_autoboxed: Option<bool>,
    /// User who automatically linked the record.
    #[serde(rename = "autoboxerKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autoboxer_key: Option<String>,
    /// Time the record was automatically linked, in epoch milliseconds.
    #[serde(rename = "autoboxingTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autoboxing_timestamp: Option<i64>,
    /// Source of the automatic link.
    #[serde(rename = "autoboxingSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autoboxing_source: Option<String>,
}

impl BoxOrganizationsItem {
    pub fn builder() -> BoxOrganizationsItemBuilder {
        <BoxOrganizationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxOrganizationsItemBuilder {
    key: Option<String>,
    is_starred: Option<bool>,
    is_autoboxed: Option<bool>,
    autoboxer_key: Option<String>,
    autoboxing_timestamp: Option<i64>,
    autoboxing_source: Option<String>,
}

impl BoxOrganizationsItemBuilder {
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

    pub fn autoboxer_key(mut self, value: impl Into<String>) -> Self {
        self.autoboxer_key = Some(value.into());
        self
    }

    pub fn autoboxing_timestamp(mut self, value: i64) -> Self {
        self.autoboxing_timestamp = Some(value);
        self
    }

    pub fn autoboxing_source(mut self, value: impl Into<String>) -> Self {
        self.autoboxing_source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BoxOrganizationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](BoxOrganizationsItemBuilder::key)
    pub fn build(self) -> Result<BoxOrganizationsItem, BuildError> {
        Ok(BoxOrganizationsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            is_starred: self.is_starred,
            is_autoboxed: self.is_autoboxed,
            autoboxer_key: self.autoboxer_key,
            autoboxing_timestamp: self.autoboxing_timestamp,
            autoboxing_source: self.autoboxing_source,
        })
    }
}
