pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An individual emoji reaction to a comment.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CommentReaction {
    /// Emoji used for this reaction.
    #[serde(default)]
    pub emoji: String,
    /// Timestamp of the reaction, in epoch milliseconds.
    #[serde(default)]
    pub timestamp: i64,
    /// Key for the user who reacted.
    #[serde(rename = "userKey")]
    #[serde(default)]
    pub user_key: String,
}

impl CommentReaction {
    pub fn builder() -> CommentReactionBuilder {
        <CommentReactionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CommentReactionBuilder {
    emoji: Option<String>,
    timestamp: Option<i64>,
    user_key: Option<String>,
}

impl CommentReactionBuilder {
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn user_key(mut self, value: impl Into<String>) -> Self {
        self.user_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CommentReaction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`emoji`](CommentReactionBuilder::emoji)
    /// - [`timestamp`](CommentReactionBuilder::timestamp)
    /// - [`user_key`](CommentReactionBuilder::user_key)
    pub fn build(self) -> Result<CommentReaction, BuildError> {
        Ok(CommentReaction {
            emoji: self.emoji.ok_or_else(|| BuildError::missing_field("emoji"))?,
            timestamp: self.timestamp.ok_or_else(|| BuildError::missing_field("timestamp"))?,
            user_key: self.user_key.ok_or_else(|| BuildError::missing_field("user_key"))?,
        })
    }
}
