pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A message source in a unified thread.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThreadMessageSource {
    /// User providing the message source.
    #[serde(rename = "userKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_key: Option<String>,
    /// Gmail message identifier.
    #[serde(rename = "messageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    /// Gmail thread identifier.
    #[serde(rename = "threadId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    /// Whether the source has Google authorization.
    #[serde(rename = "hasOauth")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_oauth: Option<bool>,
    /// Message visibility granted by this source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
    /// Google account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<String>,
}

impl ThreadMessageSource {
    pub fn builder() -> ThreadMessageSourceBuilder {
        <ThreadMessageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThreadMessageSourceBuilder {
    user_key: Option<String>,
    message_id: Option<String>,
    thread_id: Option<String>,
    has_oauth: Option<bool>,
    visibility: Option<String>,
    gid: Option<String>,
}

impl ThreadMessageSourceBuilder {
    pub fn user_key(mut self, value: impl Into<String>) -> Self {
        self.user_key = Some(value.into());
        self
    }

    pub fn message_id(mut self, value: impl Into<String>) -> Self {
        self.message_id = Some(value.into());
        self
    }

    pub fn thread_id(mut self, value: impl Into<String>) -> Self {
        self.thread_id = Some(value.into());
        self
    }

    pub fn has_oauth(mut self, value: bool) -> Self {
        self.has_oauth = Some(value);
        self
    }

    pub fn visibility(mut self, value: impl Into<String>) -> Self {
        self.visibility = Some(value.into());
        self
    }

    pub fn gid(mut self, value: impl Into<String>) -> Self {
        self.gid = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ThreadMessageSource`].
    pub fn build(self) -> Result<ThreadMessageSource, BuildError> {
        Ok(ThreadMessageSource {
            user_key: self.user_key,
            message_id: self.message_id,
            thread_id: self.thread_id,
            has_oauth: self.has_oauth,
            visibility: self.visibility,
            gid: self.gid,
        })
    }
}
