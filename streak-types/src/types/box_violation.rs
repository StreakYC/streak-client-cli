pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A box validation rule that was not satisfied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BoxViolation {
    /// Box that failed validation.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// Pipeline containing the box.
    #[serde(rename = "pipelineKey")]
    #[serde(default)]
    pub pipeline_key: String,
    /// Validation rule that produced this failure.
    #[serde(rename = "boxValidatorKey")]
    #[serde(default)]
    pub box_validator_key: String,
    /// Kind of validation failure.
    pub r#type: ValidationErrorType,
    /// Whether the rule blocks the edit or reports a warning.
    #[serde(rename = "invalidationType")]
    pub invalidation_type: InvalidationType,
    /// Message explaining the validation failure, when available.
    #[serde(rename = "errorMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Field or box property that failed a field rule.
    #[serde(rename = "fieldKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_key: Option<String>,
    /// Value returned by a formula rule that failed validation; may be a scalar, array or object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
}

impl BoxViolation {
    pub fn builder() -> BoxViolationBuilder {
        <BoxViolationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxViolationBuilder {
    box_key: Option<String>,
    pipeline_key: Option<String>,
    box_validator_key: Option<String>,
    r#type: Option<ValidationErrorType>,
    invalidation_type: Option<InvalidationType>,
    error_message: Option<String>,
    field_key: Option<String>,
    error: Option<serde_json::Value>,
}

impl BoxViolationBuilder {
    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn box_validator_key(mut self, value: impl Into<String>) -> Self {
        self.box_validator_key = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ValidationErrorType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn invalidation_type(mut self, value: InvalidationType) -> Self {
        self.invalidation_type = Some(value);
        self
    }

    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }

    pub fn field_key(mut self, value: impl Into<String>) -> Self {
        self.field_key = Some(value.into());
        self
    }

    pub fn error(mut self, value: serde_json::Value) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxViolation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`box_key`](BoxViolationBuilder::box_key)
    /// - [`pipeline_key`](BoxViolationBuilder::pipeline_key)
    /// - [`box_validator_key`](BoxViolationBuilder::box_validator_key)
    /// - [`r#type`](BoxViolationBuilder::r#type)
    /// - [`invalidation_type`](BoxViolationBuilder::invalidation_type)
    pub fn build(self) -> Result<BoxViolation, BuildError> {
        Ok(BoxViolation {
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            pipeline_key: self.pipeline_key.ok_or_else(|| BuildError::missing_field("pipeline_key"))?,
            box_validator_key: self.box_validator_key.ok_or_else(|| BuildError::missing_field("box_validator_key"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            invalidation_type: self.invalidation_type.ok_or_else(|| BuildError::missing_field("invalidation_type"))?,
            error_message: self.error_message,
            field_key: self.field_key,
            error: self.error,
        })
    }
}
