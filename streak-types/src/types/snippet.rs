pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A reusable email template, personal or shared with a pipeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Snippet {
    /// Key of the snippet.
    #[serde(default)]
    pub key: String,
    /// Name of the snippet.
    #[serde(rename = "snippetName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_name: Option<String>,
    /// Original email body in the format specified by snippetType. Start here when editing a snippet to preserve its markup, whitespace and variable syntax. Send the edited body back as snippetText in the same format.
    #[serde(rename = "snippetText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_text: Option<String>,
    /// Whether the body contains HTML or plain text.
    #[serde(rename = "snippetType")]
    pub snippet_type: SnippetType,
    /// Original email subject, if set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Use this read-only view to preview the email, draft a message or find the variables to fill for each recipient. It provides both HTML and plain text regardless of snippetType. List requests can omit it with includeTemplate=false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<SnippetTemplate>,
    /// Shortcut typed to insert the snippet.
    #[serde(rename = "snippetKeyShortcut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_key_shortcut: Option<String>,
    /// User who owns the snippet; updates set this to the editor.
    #[serde(rename = "userKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_key: Option<String>,
    /// Pipeline the snippet is shared with; omitted for personal snippets.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Whether the snippet is shared with a pipeline.
    #[serde(rename = "partOfPipeline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_of_pipeline: Option<bool>,
    /// When the snippet was created, in epoch milliseconds.
    #[serde(rename = "creationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_date: Option<i64>,
    /// When the snippet was last saved, in epoch milliseconds; zero for older records without a timestamp.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(default)]
    pub last_saved_timestamp: i64,
}

impl Snippet {
    pub fn builder() -> SnippetBuilder {
        <SnippetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SnippetBuilder {
    key: Option<String>,
    snippet_name: Option<String>,
    snippet_text: Option<String>,
    snippet_type: Option<SnippetType>,
    subject: Option<String>,
    template: Option<SnippetTemplate>,
    snippet_key_shortcut: Option<String>,
    user_key: Option<String>,
    pipeline_key: Option<String>,
    part_of_pipeline: Option<bool>,
    creation_date: Option<i64>,
    last_saved_timestamp: Option<i64>,
}

impl SnippetBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn snippet_name(mut self, value: impl Into<String>) -> Self {
        self.snippet_name = Some(value.into());
        self
    }

    pub fn snippet_text(mut self, value: impl Into<String>) -> Self {
        self.snippet_text = Some(value.into());
        self
    }

    pub fn snippet_type(mut self, value: SnippetType) -> Self {
        self.snippet_type = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn template(mut self, value: SnippetTemplate) -> Self {
        self.template = Some(value);
        self
    }

    pub fn snippet_key_shortcut(mut self, value: impl Into<String>) -> Self {
        self.snippet_key_shortcut = Some(value.into());
        self
    }

    pub fn user_key(mut self, value: impl Into<String>) -> Self {
        self.user_key = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn part_of_pipeline(mut self, value: bool) -> Self {
        self.part_of_pipeline = Some(value);
        self
    }

    pub fn creation_date(mut self, value: i64) -> Self {
        self.creation_date = Some(value);
        self
    }

    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Snippet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](SnippetBuilder::key)
    /// - [`snippet_type`](SnippetBuilder::snippet_type)
    /// - [`last_saved_timestamp`](SnippetBuilder::last_saved_timestamp)
    pub fn build(self) -> Result<Snippet, BuildError> {
        Ok(Snippet {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            snippet_name: self.snippet_name,
            snippet_text: self.snippet_text,
            snippet_type: self.snippet_type.ok_or_else(|| BuildError::missing_field("snippet_type"))?,
            subject: self.subject,
            template: self.template,
            snippet_key_shortcut: self.snippet_key_shortcut,
            user_key: self.user_key,
            pipeline_key: self.pipeline_key,
            part_of_pipeline: self.part_of_pipeline,
            creation_date: self.creation_date,
            last_saved_timestamp: self.last_saved_timestamp.ok_or_else(|| BuildError::missing_field("last_saved_timestamp"))?,
        })
    }
}
