pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An activity recorded on a box or pipeline.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct NewsfeedEntry {
    /// Key of the activity.
    #[serde(default)]
    pub key: String,
    /// User who performed the activity.
    #[serde(rename = "creatorKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_key: Option<String>,
    /// Time of the activity, in epoch milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Entity scope of the activity.
    #[serde(rename = "newsfeedEntryScope")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newsfeed_entry_scope: Option<String>,
    /// Operation performed.
    #[serde(rename = "newsfeedEntryOperation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newsfeed_entry_operation: Option<String>,
    /// Specific kind of activity.
    #[serde(rename = "newsfeedEntrySpecific")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newsfeed_entry_specific: Option<String>,
    /// Values substituted into the activity text templates.
    #[serde(rename = "specificVariables")]
    #[serde(default)]
    pub specific_variables: HashMap<String, String>,
    /// Box associated with the activity.
    #[serde(rename = "boxKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_key: Option<String>,
    /// Pipeline associated with the activity.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Whether the activity has been moved.
    #[serde(default)]
    pub moved: bool,
    /// Activity text template for a global feed.
    #[serde(rename = "storyTextGlobal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story_text_global: Option<String>,
    /// Activity text template for a pipeline feed.
    #[serde(rename = "storyTextPipeline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story_text_pipeline: Option<String>,
    /// Activity text template for a box timeline.
    #[serde(rename = "storyTextBox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story_text_box: Option<String>,
    /// Display name of the activity author.
    #[serde(rename = "userText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_text: Option<String>,
    /// Expanded display name of the activity author.
    #[serde(rename = "expandedUserText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded_user_text: Option<String>,
    /// Additional activity detail template.
    #[serde(rename = "detailText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_text: Option<String>,
    /// Profile image URL of the activity author.
    #[serde(rename = "userImageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_image_url: Option<String>,
    /// Keys of activities combined into this item.
    #[serde(rename = "collapsedEntries")]
    #[serde(default)]
    pub collapsed_entries: Vec<String>,
    /// Time the activity was last saved, in epoch milliseconds.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_saved_timestamp: Option<i64>,
}

impl NewsfeedEntry {
    pub fn builder() -> NewsfeedEntryBuilder {
        <NewsfeedEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NewsfeedEntryBuilder {
    key: Option<String>,
    creator_key: Option<String>,
    timestamp: Option<i64>,
    newsfeed_entry_scope: Option<String>,
    newsfeed_entry_operation: Option<String>,
    newsfeed_entry_specific: Option<String>,
    specific_variables: Option<HashMap<String, String>>,
    box_key: Option<String>,
    pipeline_key: Option<String>,
    moved: Option<bool>,
    story_text_global: Option<String>,
    story_text_pipeline: Option<String>,
    story_text_box: Option<String>,
    user_text: Option<String>,
    expanded_user_text: Option<String>,
    detail_text: Option<String>,
    user_image_url: Option<String>,
    collapsed_entries: Option<Vec<String>>,
    last_saved_timestamp: Option<i64>,
}

impl NewsfeedEntryBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn newsfeed_entry_scope(mut self, value: impl Into<String>) -> Self {
        self.newsfeed_entry_scope = Some(value.into());
        self
    }

    pub fn newsfeed_entry_operation(mut self, value: impl Into<String>) -> Self {
        self.newsfeed_entry_operation = Some(value.into());
        self
    }

    pub fn newsfeed_entry_specific(mut self, value: impl Into<String>) -> Self {
        self.newsfeed_entry_specific = Some(value.into());
        self
    }

    pub fn specific_variables(mut self, value: HashMap<String, String>) -> Self {
        self.specific_variables = Some(value);
        self
    }

    pub fn box_key(mut self, value: impl Into<String>) -> Self {
        self.box_key = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn moved(mut self, value: bool) -> Self {
        self.moved = Some(value);
        self
    }

    pub fn story_text_global(mut self, value: impl Into<String>) -> Self {
        self.story_text_global = Some(value.into());
        self
    }

    pub fn story_text_pipeline(mut self, value: impl Into<String>) -> Self {
        self.story_text_pipeline = Some(value.into());
        self
    }

    pub fn story_text_box(mut self, value: impl Into<String>) -> Self {
        self.story_text_box = Some(value.into());
        self
    }

    pub fn user_text(mut self, value: impl Into<String>) -> Self {
        self.user_text = Some(value.into());
        self
    }

    pub fn expanded_user_text(mut self, value: impl Into<String>) -> Self {
        self.expanded_user_text = Some(value.into());
        self
    }

    pub fn detail_text(mut self, value: impl Into<String>) -> Self {
        self.detail_text = Some(value.into());
        self
    }

    pub fn user_image_url(mut self, value: impl Into<String>) -> Self {
        self.user_image_url = Some(value.into());
        self
    }

    pub fn collapsed_entries(mut self, value: Vec<String>) -> Self {
        self.collapsed_entries = Some(value);
        self
    }

    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NewsfeedEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](NewsfeedEntryBuilder::key)
    /// - [`specific_variables`](NewsfeedEntryBuilder::specific_variables)
    /// - [`moved`](NewsfeedEntryBuilder::moved)
    /// - [`collapsed_entries`](NewsfeedEntryBuilder::collapsed_entries)
    pub fn build(self) -> Result<NewsfeedEntry, BuildError> {
        Ok(NewsfeedEntry {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            creator_key: self.creator_key,
            timestamp: self.timestamp,
            newsfeed_entry_scope: self.newsfeed_entry_scope,
            newsfeed_entry_operation: self.newsfeed_entry_operation,
            newsfeed_entry_specific: self.newsfeed_entry_specific,
            specific_variables: self.specific_variables.ok_or_else(|| BuildError::missing_field("specific_variables"))?,
            box_key: self.box_key,
            pipeline_key: self.pipeline_key,
            moved: self.moved.ok_or_else(|| BuildError::missing_field("moved"))?,
            story_text_global: self.story_text_global,
            story_text_pipeline: self.story_text_pipeline,
            story_text_box: self.story_text_box,
            user_text: self.user_text,
            expanded_user_text: self.expanded_user_text,
            detail_text: self.detail_text,
            user_image_url: self.user_image_url,
            collapsed_entries: self.collapsed_entries.ok_or_else(|| BuildError::missing_field("collapsed_entries"))?,
            last_saved_timestamp: self.last_saved_timestamp,
        })
    }
}
