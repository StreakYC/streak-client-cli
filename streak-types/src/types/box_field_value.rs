pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BoxFieldValue {
        String(String),

        Boolean(bool),

        Long(i64),

        StringList(Vec<String>),

        BoxFormulaField(BoxFormulaField),
}

impl BoxFieldValue {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self, Self::Boolean(_))
    }

    pub fn is_long(&self) -> bool {
        matches!(self, Self::Long(_))
    }

    pub fn is_string_list(&self) -> bool {
        matches!(self, Self::StringList(_))
    }

    pub fn is_box_formula_field(&self) -> bool {
        matches!(self, Self::BoxFormulaField(_))
    }


    pub fn as_string(&self) -> Option<&str> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_boolean(&self) -> Option<&bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_boolean(self) -> Option<bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_long(&self) -> Option<&i64> {
        match self {
                    Self::Long(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_long(self) -> Option<i64> {
        match self {
                    Self::Long(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_string_list(&self) -> Option<&Vec<String>> {
        match self {
                    Self::StringList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string_list(self) -> Option<Vec<String>> {
        match self {
                    Self::StringList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_box_formula_field(&self) -> Option<&BoxFormulaField> {
        match self {
                    Self::BoxFormulaField(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_box_formula_field(self) -> Option<BoxFormulaField> {
        match self {
                    Self::BoxFormulaField(value) => Some(value),
                    _ => None,
                }
    }
}
