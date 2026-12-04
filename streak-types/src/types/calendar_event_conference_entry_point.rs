pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A way to join an event's conference.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventConferenceEntryPoint {
    /// Joining method, such as video, phone, sip, or more.
    #[serde(rename = "entryPointType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_point_type: Option<String>,
    /// URI used to join by this method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Display label for this joining method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Meeting code used to join the conference.
    #[serde(rename = "meetingCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meeting_code: Option<String>,
    /// Access code for this joining method.
    #[serde(rename = "accessCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_code: Option<String>,
    /// Passcode for this joining method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passcode: Option<String>,
    /// Password for this joining method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// PIN for this joining method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
}

impl CalendarEventConferenceEntryPoint {
    pub fn builder() -> CalendarEventConferenceEntryPointBuilder {
        <CalendarEventConferenceEntryPointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventConferenceEntryPointBuilder {
    entry_point_type: Option<String>,
    uri: Option<String>,
    label: Option<String>,
    meeting_code: Option<String>,
    access_code: Option<String>,
    passcode: Option<String>,
    password: Option<String>,
    pin: Option<String>,
}

impl CalendarEventConferenceEntryPointBuilder {
    pub fn entry_point_type(mut self, value: impl Into<String>) -> Self {
        self.entry_point_type = Some(value.into());
        self
    }

    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn meeting_code(mut self, value: impl Into<String>) -> Self {
        self.meeting_code = Some(value.into());
        self
    }

    pub fn access_code(mut self, value: impl Into<String>) -> Self {
        self.access_code = Some(value.into());
        self
    }

    pub fn passcode(mut self, value: impl Into<String>) -> Self {
        self.passcode = Some(value.into());
        self
    }

    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    pub fn pin(mut self, value: impl Into<String>) -> Self {
        self.pin = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventConferenceEntryPoint`].
    pub fn build(self) -> Result<CalendarEventConferenceEntryPoint, BuildError> {
        Ok(CalendarEventConferenceEntryPoint {
            entry_point_type: self.entry_point_type,
            uri: self.uri,
            label: self.label,
            meeting_code: self.meeting_code,
            access_code: self.access_code,
            passcode: self.passcode,
            password: self.password,
            pin: self.pin,
        })
    }
}
