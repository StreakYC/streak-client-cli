pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A formula field and its most recent calculation result.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BoxFormulaField {
    /// Most recent calculated value; may be a scalar, array or object.
    #[serde(rename = "calculationValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation_value: Option<serde_json::Value>,
    /// Reason the calculation failed, when available.
    #[serde(rename = "errorDetails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_details: Option<String>,
    /// Type recorded for the calculated value.
    #[serde(rename = "calculationValueType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation_value_type: Option<String>,
    /// Formula set on this box, when it overrides the pipeline formula.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// Time the formula field was created, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_timestamp: Option<i64>,
    /// Time the formula was last changed, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_timestamp: Option<i64>,
    /// Time the formula was last calculated, in epoch milliseconds.
    #[serde(rename = "lastCalculatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_calculated_timestamp: Option<i64>,
    /// Status of the formula calculation.
    #[serde(rename = "calculationStatus")]
    pub calculation_status: CalculationStatus,
}

impl BoxFormulaField {
    pub fn builder() -> BoxFormulaFieldBuilder {
        <BoxFormulaFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxFormulaFieldBuilder {
    calculation_value: Option<serde_json::Value>,
    error_details: Option<String>,
    calculation_value_type: Option<String>,
    formula: Option<String>,
    creation_timestamp: Option<i64>,
    last_updated_timestamp: Option<i64>,
    last_calculated_timestamp: Option<i64>,
    calculation_status: Option<CalculationStatus>,
}

impl BoxFormulaFieldBuilder {
    pub fn calculation_value(mut self, value: serde_json::Value) -> Self {
        self.calculation_value = Some(value);
        self
    }

    pub fn error_details(mut self, value: impl Into<String>) -> Self {
        self.error_details = Some(value.into());
        self
    }

    pub fn calculation_value_type(mut self, value: impl Into<String>) -> Self {
        self.calculation_value_type = Some(value.into());
        self
    }

    pub fn formula(mut self, value: impl Into<String>) -> Self {
        self.formula = Some(value.into());
        self
    }

    pub fn creation_timestamp(mut self, value: i64) -> Self {
        self.creation_timestamp = Some(value);
        self
    }

    pub fn last_updated_timestamp(mut self, value: i64) -> Self {
        self.last_updated_timestamp = Some(value);
        self
    }

    pub fn last_calculated_timestamp(mut self, value: i64) -> Self {
        self.last_calculated_timestamp = Some(value);
        self
    }

    pub fn calculation_status(mut self, value: CalculationStatus) -> Self {
        self.calculation_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxFormulaField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`calculation_status`](BoxFormulaFieldBuilder::calculation_status)
    pub fn build(self) -> Result<BoxFormulaField, BuildError> {
        Ok(BoxFormulaField {
            calculation_value: self.calculation_value,
            error_details: self.error_details,
            calculation_value_type: self.calculation_value_type,
            formula: self.formula,
            creation_timestamp: self.creation_timestamp,
            last_updated_timestamp: self.last_updated_timestamp,
            last_calculated_timestamp: self.last_calculated_timestamp,
            calculation_status: self.calculation_status.ok_or_else(|| BuildError::missing_field("calculation_status"))?,
        })
    }
}
