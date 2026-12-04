pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Formula override for this box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct BoxFormulaInput {
    /// Formula text. An empty string restores the pipeline formula; null leaves the formula unchanged.
    pub formula: Option<String>,
}

impl BoxFormulaInput {
    pub fn builder() -> BoxFormulaInputBuilder {
        <BoxFormulaInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxFormulaInputBuilder {
    formula: Option<String>,
}

impl BoxFormulaInputBuilder {
    pub fn formula(mut self, value: impl Into<String>) -> Self {
        self.formula = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BoxFormulaInput`].
    pub fn build(self) -> Result<BoxFormulaInput, BuildError> {
        Ok(BoxFormulaInput {
            formula: self.formula,
        })
    }
}
