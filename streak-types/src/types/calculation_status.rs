pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CalculationStatus {
    NotAttempted,
    Success,
    PendingWaitingOnDependency,
    FailureSyntax,
    FailureRuntime,
    FailureBadReference,
    FailureCircular,
    FailureTimeout,
    FailureDependentOnFailedFormula,
    FailureUnknownReason,
    FailureNotSupportedReturnValue,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CalculationStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotAttempted => serializer.serialize_str("NOT_ATTEMPTED"),
            Self::Success => serializer.serialize_str("SUCCESS"),
            Self::PendingWaitingOnDependency => serializer.serialize_str("PENDING_WAITING_ON_DEPENDENCY"),
            Self::FailureSyntax => serializer.serialize_str("FAILURE_SYNTAX"),
            Self::FailureRuntime => serializer.serialize_str("FAILURE_RUNTIME"),
            Self::FailureBadReference => serializer.serialize_str("FAILURE_BAD_REFERENCE"),
            Self::FailureCircular => serializer.serialize_str("FAILURE_CIRCULAR"),
            Self::FailureTimeout => serializer.serialize_str("FAILURE_TIMEOUT"),
            Self::FailureDependentOnFailedFormula => serializer.serialize_str("FAILURE_DEPENDENT_ON_FAILED_FORMULA"),
            Self::FailureUnknownReason => serializer.serialize_str("FAILURE_UNKNOWN_REASON"),
            Self::FailureNotSupportedReturnValue => serializer.serialize_str("FAILURE_NOT_SUPPORTED_RETURN_VALUE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CalculationStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NOT_ATTEMPTED" => Ok(Self::NotAttempted),
            "SUCCESS" => Ok(Self::Success),
            "PENDING_WAITING_ON_DEPENDENCY" => Ok(Self::PendingWaitingOnDependency),
            "FAILURE_SYNTAX" => Ok(Self::FailureSyntax),
            "FAILURE_RUNTIME" => Ok(Self::FailureRuntime),
            "FAILURE_BAD_REFERENCE" => Ok(Self::FailureBadReference),
            "FAILURE_CIRCULAR" => Ok(Self::FailureCircular),
            "FAILURE_TIMEOUT" => Ok(Self::FailureTimeout),
            "FAILURE_DEPENDENT_ON_FAILED_FORMULA" => Ok(Self::FailureDependentOnFailedFormula),
            "FAILURE_UNKNOWN_REASON" => Ok(Self::FailureUnknownReason),
            "FAILURE_NOT_SUPPORTED_RETURN_VALUE" => Ok(Self::FailureNotSupportedReturnValue),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CalculationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAttempted => write!(f, "NOT_ATTEMPTED"),
            Self::Success => write!(f, "SUCCESS"),
            Self::PendingWaitingOnDependency => write!(f, "PENDING_WAITING_ON_DEPENDENCY"),
            Self::FailureSyntax => write!(f, "FAILURE_SYNTAX"),
            Self::FailureRuntime => write!(f, "FAILURE_RUNTIME"),
            Self::FailureBadReference => write!(f, "FAILURE_BAD_REFERENCE"),
            Self::FailureCircular => write!(f, "FAILURE_CIRCULAR"),
            Self::FailureTimeout => write!(f, "FAILURE_TIMEOUT"),
            Self::FailureDependentOnFailedFormula => write!(f, "FAILURE_DEPENDENT_ON_FAILED_FORMULA"),
            Self::FailureUnknownReason => write!(f, "FAILURE_UNKNOWN_REASON"),
            Self::FailureNotSupportedReturnValue => write!(f, "FAILURE_NOT_SUPPORTED_RETURN_VALUE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
