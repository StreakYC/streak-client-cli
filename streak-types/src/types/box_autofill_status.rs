pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// AI autofill progress for one box field.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BoxAutofillStatus {
    /// Current state of the autofill operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Failure detail when autofill could not finish.
    #[serde(rename = "failureMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_message: Option<String>,
    /// Whether AI autofill populated this field.
    #[serde(rename = "wasPopulated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was_populated: Option<bool>,
}

impl BoxAutofillStatus {
    pub fn builder() -> BoxAutofillStatusBuilder {
        <BoxAutofillStatusBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxAutofillStatusBuilder {
    status: Option<String>,
    failure_message: Option<String>,
    was_populated: Option<bool>,
}

impl BoxAutofillStatusBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn failure_message(mut self, value: impl Into<String>) -> Self {
        self.failure_message = Some(value.into());
        self
    }

    pub fn was_populated(mut self, value: bool) -> Self {
        self.was_populated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxAutofillStatus`].
    pub fn build(self) -> Result<BoxAutofillStatus, BuildError> {
        Ok(BoxAutofillStatus {
            status: self.status,
            failure_message: self.failure_message,
            was_populated: self.was_populated,
        })
    }
}
