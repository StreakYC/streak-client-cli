pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A complete custom field definition for team contacts or organizations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DirectoryFieldBody {
    /// Display name for the field. Leading and trailing spaces are removed.
    #[serde(default)]
    pub name: String,
    /// Data type stored by the field.
    pub r#type: FieldType,
    /// Default text for the field. Omit to leave the field without a default.
    #[serde(rename = "defaultValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    /// Complete dropdown option list, when applicable.
    #[serde(rename = "dropdownSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropdown_settings: Option<TeamDropdownSettingsUpdate>,
    /// Complete tag list, when applicable.
    #[serde(rename = "tagSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_settings: Option<TeamTagSettingsUpdate>,
}

impl DirectoryFieldBody {
    pub fn builder() -> DirectoryFieldBodyBuilder {
        <DirectoryFieldBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DirectoryFieldBodyBuilder {
    name: Option<String>,
    r#type: Option<FieldType>,
    default_value: Option<String>,
    dropdown_settings: Option<TeamDropdownSettingsUpdate>,
    tag_settings: Option<TeamTagSettingsUpdate>,
}

impl DirectoryFieldBodyBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: FieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn dropdown_settings(mut self, value: TeamDropdownSettingsUpdate) -> Self {
        self.dropdown_settings = Some(value);
        self
    }

    pub fn tag_settings(mut self, value: TeamTagSettingsUpdate) -> Self {
        self.tag_settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DirectoryFieldBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](DirectoryFieldBodyBuilder::name)
    /// - [`r#type`](DirectoryFieldBodyBuilder::r#type)
    pub fn build(self) -> Result<DirectoryFieldBody, BuildError> {
        Ok(DirectoryFieldBody {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            default_value: self.default_value,
            dropdown_settings: self.dropdown_settings,
            tag_settings: self.tag_settings,
        })
    }
}
