pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A permission-filtered summary of a boxed email thread.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UnifiedThreadSummary {
    /// User who added the thread.
    #[serde(rename = "creatorKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_key: Option<String>,
    /// Box containing the thread.
    #[serde(rename = "boxKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_key: Option<String>,
    /// Boxes linked to the thread.
    #[serde(rename = "boxKeys")]
    #[serde(default)]
    pub box_keys: Vec<String>,
    /// Gmail thread identifier on the box link.
    #[serde(rename = "threadGmailId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_gmail_id: Option<String>,
    /// Pipeline containing the box.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Time the thread link was created, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_timestamp: Option<i64>,
    /// Time the thread link was updated, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_timestamp: Option<i64>,
    /// Key of the thread link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Whether the requester owns the thread link.
    #[serde(rename = "isRequestingUserOwner")]
    #[serde(default)]
    pub is_requesting_user_owner: bool,
    /// Whether the requester has a copy of the thread.
    #[serde(rename = "doesRequestingUserHaveThread")]
    #[serde(default)]
    pub does_requesting_user_have_thread: bool,
    /// Gmail thread identifier for the requester.
    #[serde(rename = "requestingUserThreadGmailId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requesting_user_thread_gmail_id: Option<String>,
    /// Time of the newest email, in epoch milliseconds.
    #[serde(rename = "lastEmailTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_timestamp: Option<i64>,
    /// Number of messages in the unified thread.
    #[serde(rename = "numberOfEmails")]
    #[serde(default)]
    pub number_of_emails: i64,
    /// Thread subject available to the requester.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Keys of legacy file records for thread attachments.
    #[serde(rename = "fileKeys")]
    #[serde(default)]
    pub file_keys: Vec<String>,
    /// Automatic boxing rules linked to this thread.
    #[serde(rename = "autoboxLinks")]
    #[serde(default)]
    pub autobox_links: Vec<ThreadAutobox>,
    /// Email addresses associated with the thread.
    #[serde(rename = "emailAddresses")]
    #[serde(default)]
    pub email_addresses: Vec<String>,
    /// Sender address of the newest message.
    #[serde(rename = "lastEmailFrom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_from: Option<String>,
    /// Participant display names.
    #[serde(default)]
    pub names: Vec<String>,
    /// Time the summary was last saved, when present.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_saved_timestamp: Option<i64>,
    /// Sender addresses paired with message send times. Omitted when message metadata is unavailable.
    #[serde(rename = "senderEmailSendTimestampPairs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_email_send_timestamp_pairs: Option<Vec<ThreadSenderTimestamp>>,
    /// Message sources and their access information.
    #[serde(default)]
    pub sources: Vec<ThreadMessageSource>,
}

impl UnifiedThreadSummary {
    pub fn builder() -> UnifiedThreadSummaryBuilder {
        <UnifiedThreadSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnifiedThreadSummaryBuilder {
    creator_key: Option<String>,
    box_key: Option<String>,
    box_keys: Option<Vec<String>>,
    thread_gmail_id: Option<String>,
    pipeline_key: Option<String>,
    creation_timestamp: Option<i64>,
    last_updated_timestamp: Option<i64>,
    key: Option<String>,
    is_requesting_user_owner: Option<bool>,
    does_requesting_user_have_thread: Option<bool>,
    requesting_user_thread_gmail_id: Option<String>,
    last_email_timestamp: Option<i64>,
    number_of_emails: Option<i64>,
    subject: Option<String>,
    file_keys: Option<Vec<String>>,
    autobox_links: Option<Vec<ThreadAutobox>>,
    email_addresses: Option<Vec<String>>,
    last_email_from: Option<String>,
    names: Option<Vec<String>>,
    last_saved_timestamp: Option<i64>,
    sender_email_send_timestamp_pairs: Option<Vec<ThreadSenderTimestamp>>,
    sources: Option<Vec<ThreadMessageSource>>,
}

impl UnifiedThreadSummaryBuilder {
    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn box_keys(mut self, value: Vec<String>) -> Self {
        self.box_keys = Some(value);
        self
    }

    pub fn thread_gmail_id(mut self, value: impl Into<String>) -> Self {
        self.thread_gmail_id = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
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

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn is_requesting_user_owner(mut self, value: bool) -> Self {
        self.is_requesting_user_owner = Some(value);
        self
    }

    pub fn does_requesting_user_have_thread(mut self, value: bool) -> Self {
        self.does_requesting_user_have_thread = Some(value);
        self
    }

    pub fn requesting_user_thread_gmail_id(mut self, value: impl Into<String>) -> Self {
        self.requesting_user_thread_gmail_id = Some(value.into());
        self
    }

    pub fn last_email_timestamp(mut self, value: i64) -> Self {
        self.last_email_timestamp = Some(value);
        self
    }

    pub fn number_of_emails(mut self, value: i64) -> Self {
        self.number_of_emails = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn file_keys(mut self, value: Vec<String>) -> Self {
        self.file_keys = Some(value);
        self
    }

    pub fn autobox_links(mut self, value: Vec<ThreadAutobox>) -> Self {
        self.autobox_links = Some(value);
        self
    }

    pub fn email_addresses(mut self, value: Vec<String>) -> Self {
        self.email_addresses = Some(value);
        self
    }

    pub fn last_email_from(mut self, value: impl Into<String>) -> Self {
        self.last_email_from = Some(value.into());
        self
    }

    pub fn names(mut self, value: Vec<String>) -> Self {
        self.names = Some(value);
        self
    }

    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    pub fn sender_email_send_timestamp_pairs(mut self, value: Vec<ThreadSenderTimestamp>) -> Self {
        self.sender_email_send_timestamp_pairs = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<ThreadMessageSource>) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UnifiedThreadSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`box_keys`](UnifiedThreadSummaryBuilder::box_keys)
    /// - [`is_requesting_user_owner`](UnifiedThreadSummaryBuilder::is_requesting_user_owner)
    /// - [`does_requesting_user_have_thread`](UnifiedThreadSummaryBuilder::does_requesting_user_have_thread)
    /// - [`number_of_emails`](UnifiedThreadSummaryBuilder::number_of_emails)
    /// - [`file_keys`](UnifiedThreadSummaryBuilder::file_keys)
    /// - [`autobox_links`](UnifiedThreadSummaryBuilder::autobox_links)
    /// - [`email_addresses`](UnifiedThreadSummaryBuilder::email_addresses)
    /// - [`names`](UnifiedThreadSummaryBuilder::names)
    /// - [`sources`](UnifiedThreadSummaryBuilder::sources)
    pub fn build(self) -> Result<UnifiedThreadSummary, BuildError> {
        Ok(UnifiedThreadSummary {
            creator_key: self.creator_key,
            box_key: self.box_key,
            box_keys: self.box_keys.ok_or_else(|| BuildError::missing_field("box_keys"))?,
            thread_gmail_id: self.thread_gmail_id,
            pipeline_key: self.pipeline_key,
            creation_timestamp: self.creation_timestamp,
            last_updated_timestamp: self.last_updated_timestamp,
            key: self.key,
            is_requesting_user_owner: self.is_requesting_user_owner.ok_or_else(|| BuildError::missing_field("is_requesting_user_owner"))?,
            does_requesting_user_have_thread: self.does_requesting_user_have_thread.ok_or_else(|| BuildError::missing_field("does_requesting_user_have_thread"))?,
            requesting_user_thread_gmail_id: self.requesting_user_thread_gmail_id,
            last_email_timestamp: self.last_email_timestamp,
            number_of_emails: self.number_of_emails.ok_or_else(|| BuildError::missing_field("number_of_emails"))?,
            subject: self.subject,
            file_keys: self.file_keys.ok_or_else(|| BuildError::missing_field("file_keys"))?,
            autobox_links: self.autobox_links.ok_or_else(|| BuildError::missing_field("autobox_links"))?,
            email_addresses: self.email_addresses.ok_or_else(|| BuildError::missing_field("email_addresses"))?,
            last_email_from: self.last_email_from,
            names: self.names.ok_or_else(|| BuildError::missing_field("names"))?,
            last_saved_timestamp: self.last_saved_timestamp,
            sender_email_send_timestamp_pairs: self.sender_email_send_timestamp_pairs,
            sources: self.sources.ok_or_else(|| BuildError::missing_field("sources"))?,
        })
    }
}
