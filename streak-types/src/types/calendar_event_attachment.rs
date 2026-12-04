pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A file attached to a Google Calendar event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CalendarEventAttachment {
    /// Identifier of the attached file in Google Drive.
    #[serde(rename = "fileId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// URL for opening the attached file.
    #[serde(rename = "fileUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_url: Option<String>,
    /// URL of the attached file's icon.
    #[serde(rename = "iconLink")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_link: Option<String>,
    /// MIME type of the attached file.
    #[serde(rename = "mimeType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Title of the attached file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl CalendarEventAttachment {
    pub fn builder() -> CalendarEventAttachmentBuilder {
        <CalendarEventAttachmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CalendarEventAttachmentBuilder {
    file_id: Option<String>,
    file_url: Option<String>,
    icon_link: Option<String>,
    mime_type: Option<String>,
    title: Option<String>,
}

impl CalendarEventAttachmentBuilder {
    pub fn file_id(mut self, value: impl Into<String>) -> Self {
        self.file_id = Some(value.into());
        self
    }

    pub fn file_url(mut self, value: impl Into<String>) -> Self {
        self.file_url = Some(value.into());
        self
    }

    pub fn icon_link(mut self, value: impl Into<String>) -> Self {
        self.icon_link = Some(value.into());
        self
    }

    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CalendarEventAttachment`].
    pub fn build(self) -> Result<CalendarEventAttachment, BuildError> {
        Ok(CalendarEventAttachment {
            file_id: self.file_id,
            file_url: self.file_url,
            icon_link: self.icon_link,
            mime_type: self.mime_type,
            title: self.title,
        })
    }
}
