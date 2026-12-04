pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A file attached to a box.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct File {
    /// Storage type for this file.
    #[serde(rename = "fileType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_type: Option<String>,
    /// User who owns this file.
    #[serde(rename = "fileOwner")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_owner: Option<String>,
    /// Time the file was added, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_timestamp: Option<i64>,
    /// Time the file was last updated, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_timestamp: Option<i64>,
    /// File size in bytes as a decimal string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// MIME type of the file.
    #[serde(rename = "mimeType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// File name including its extension.
    #[serde(rename = "fileName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Base name of the file.
    #[serde(rename = "mainFileName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_file_name: Option<String>,
    /// Authorized URL for downloading this attachment.
    #[serde(rename = "directUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_url: Option<String>,
    /// URL for opening the file in Google Drive.
    #[serde(rename = "driveUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_url: Option<String>,
    /// Google Drive file identifier.
    #[serde(rename = "driveFileId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_file_id: Option<String>,
    /// Icon URL supplied by Google Drive.
    #[serde(rename = "driveIconUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_icon_url: Option<String>,
    /// Google Drive owner identifier.
    #[serde(rename = "driveOwnerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_owner_id: Option<String>,
    /// Box where the Drive file was added.
    #[serde(rename = "driveBoxKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive_box_key: Option<String>,
    /// Whether the requester owns this Google Drive file.
    #[serde(rename = "isCurrentUserOwnerInDrive")]
    #[serde(default)]
    pub is_current_user_owner_in_drive: bool,
    /// Key for the file.
    #[serde(default)]
    pub key: String,
    /// Box containing this file in the timeline.
    #[serde(rename = "boxKey")]
    #[serde(default)]
    pub box_key: String,
    /// Gmail attachment identifier.
    #[serde(rename = "gmailAPIFileId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gmail_api_file_id: Option<String>,
    /// Gmail message containing the attachment.
    #[serde(rename = "gmailMessageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gmail_message_id: Option<String>,
}

impl File {
    pub fn builder() -> FileBuilder {
        <FileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FileBuilder {
    file_type: Option<String>,
    file_owner: Option<String>,
    creation_timestamp: Option<i64>,
    last_updated_timestamp: Option<i64>,
    size: Option<String>,
    mime_type: Option<String>,
    file_name: Option<String>,
    main_file_name: Option<String>,
    direct_url: Option<String>,
    drive_url: Option<String>,
    drive_file_id: Option<String>,
    drive_icon_url: Option<String>,
    drive_owner_id: Option<String>,
    drive_box_key: Option<String>,
    is_current_user_owner_in_drive: Option<bool>,
    key: Option<String>,
    box_key: Option<String>,
    gmail_api_file_id: Option<String>,
    gmail_message_id: Option<String>,
}

impl FileBuilder {
    pub fn file_type(mut self, value: impl Into<String>) -> Self {
        self.file_type = Some(value.into());
        self
    }

    pub fn file_owner(mut self, value: impl Into<String>) -> Self {
        self.file_owner = Some(value.into());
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

    pub fn size(mut self, value: impl Into<String>) -> Self {
        self.size = Some(value.into());
        self
    }

    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn main_file_name(mut self, value: impl Into<String>) -> Self {
        self.main_file_name = Some(value.into());
        self
    }

    pub fn direct_url(mut self, value: impl Into<String>) -> Self {
        self.direct_url = Some(value.into());
        self
    }

    pub fn drive_url(mut self, value: impl Into<String>) -> Self {
        self.drive_url = Some(value.into());
        self
    }

    pub fn drive_file_id(mut self, value: impl Into<String>) -> Self {
        self.drive_file_id = Some(value.into());
        self
    }

    pub fn drive_icon_url(mut self, value: impl Into<String>) -> Self {
        self.drive_icon_url = Some(value.into());
        self
    }

    pub fn drive_owner_id(mut self, value: impl Into<String>) -> Self {
        self.drive_owner_id = Some(value.into());
        self
    }

    pub fn drive_box_key(mut self, value: impl Into<String>) -> Self {
        self.drive_box_key = Some(value.into());
        self
    }

    pub fn is_current_user_owner_in_drive(mut self, value: bool) -> Self {
        self.is_current_user_owner_in_drive = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn gmail_api_file_id(mut self, value: impl Into<String>) -> Self {
        self.gmail_api_file_id = Some(value.into());
        self
    }

    pub fn gmail_message_id(mut self, value: impl Into<String>) -> Self {
        self.gmail_message_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`File`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_current_user_owner_in_drive`](FileBuilder::is_current_user_owner_in_drive)
    /// - [`key`](FileBuilder::key)
    /// - [`box_key`](FileBuilder::box_key)
    pub fn build(self) -> Result<File, BuildError> {
        Ok(File {
            file_type: self.file_type,
            file_owner: self.file_owner,
            creation_timestamp: self.creation_timestamp,
            last_updated_timestamp: self.last_updated_timestamp,
            size: self.size,
            mime_type: self.mime_type,
            file_name: self.file_name,
            main_file_name: self.main_file_name,
            direct_url: self.direct_url,
            drive_url: self.drive_url,
            drive_file_id: self.drive_file_id,
            drive_icon_url: self.drive_icon_url,
            drive_owner_id: self.drive_owner_id,
            drive_box_key: self.drive_box_key,
            is_current_user_owner_in_drive: self.is_current_user_owner_in_drive.ok_or_else(|| BuildError::missing_field("is_current_user_owner_in_drive"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            box_key: self.box_key.ok_or_else(|| BuildError::missing_field("box_key"))?,
            gmail_api_file_id: self.gmail_api_file_id,
            gmail_message_id: self.gmail_message_id,
        })
    }
}
