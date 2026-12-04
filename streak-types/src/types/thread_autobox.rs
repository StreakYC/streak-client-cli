pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An automatic boxing rule linked to a thread.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThreadAutobox {
    /// Gmail thread identifier.
    #[serde(rename = "threadGmailId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_gmail_id: Option<String>,
    /// Type of automatic boxing rule.
    #[serde(rename = "autoboxType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autobox_type: Option<String>,
    /// Sender address or domain matched by the rule.
    #[serde(rename = "senderEmailOrDomain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_email_or_domain: Option<String>,
    /// User who created the rule.
    #[serde(rename = "creatorKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_key: Option<String>,
}

impl ThreadAutobox {
    pub fn builder() -> ThreadAutoboxBuilder {
        <ThreadAutoboxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThreadAutoboxBuilder {
    thread_gmail_id: Option<String>,
    autobox_type: Option<String>,
    sender_email_or_domain: Option<String>,
    creator_key: Option<String>,
}

impl ThreadAutoboxBuilder {
    pub fn thread_gmail_id(mut self, value: impl Into<String>) -> Self {
        self.thread_gmail_id = Some(value.into());
        self
    }

    pub fn autobox_type(mut self, value: impl Into<String>) -> Self {
        self.autobox_type = Some(value.into());
        self
    }

    pub fn sender_email_or_domain(mut self, value: impl Into<String>) -> Self {
        self.sender_email_or_domain = Some(value.into());
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ThreadAutobox`].
    pub fn build(self) -> Result<ThreadAutobox, BuildError> {
        Ok(ThreadAutobox {
            thread_gmail_id: self.thread_gmail_id,
            autobox_type: self.autobox_type,
            sender_email_or_domain: self.sender_email_or_domain,
            creator_key: self.creator_key,
        })
    }
}
