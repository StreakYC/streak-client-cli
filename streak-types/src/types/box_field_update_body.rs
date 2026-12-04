pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxFieldUpdateBody {
    /// Field value. Omit or use null to clear the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<BoxFieldUpdateBodyValue>,
    /// Override blocking box validation rules when the current user has permission.
    #[serde(rename = "overrideValidator")]
    #[serde(skip)]
    pub override_validator: Option<bool>,
}

impl BoxFieldUpdateBody {
    pub fn builder() -> BoxFieldUpdateBodyBuilder {
        <BoxFieldUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxFieldUpdateBodyBuilder {
    value: Option<BoxFieldUpdateBodyValue>,
    override_validator: Option<bool>,
}

impl BoxFieldUpdateBodyBuilder {
    pub fn value(mut self, value: BoxFieldUpdateBodyValue) -> Self {
        self.value = Some(value);
        self
    }

    pub fn override_validator(mut self, value: bool) -> Self {
        self.override_validator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxFieldUpdateBody`].
    pub fn build(self) -> Result<BoxFieldUpdateBody, BuildError> {
        Ok(BoxFieldUpdateBody {
            value: self.value,
            override_validator: self.override_validator,
        })
    }
}

