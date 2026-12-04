pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A sender and message send time.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ThreadSenderTimestamp {
    /// Normalized sender email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Message send time in epoch milliseconds.
    #[serde(rename = "sendTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_timestamp: Option<i64>,
}

impl ThreadSenderTimestamp {
    pub fn builder() -> ThreadSenderTimestampBuilder {
        <ThreadSenderTimestampBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ThreadSenderTimestampBuilder {
    email: Option<String>,
    send_timestamp: Option<i64>,
}

impl ThreadSenderTimestampBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn send_timestamp(mut self, value: i64) -> Self {
        self.send_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ThreadSenderTimestamp`].
    pub fn build(self) -> Result<ThreadSenderTimestamp, BuildError> {
        Ok(ThreadSenderTimestamp {
            email: self.email,
            send_timestamp: self.send_timestamp,
        })
    }
}
