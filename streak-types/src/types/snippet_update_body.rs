pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SnippetUpdateBody {
    /// New name; must be nonblank and at most 499 characters.
    #[serde(rename = "snippetName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_name: Option<String>,
    /// Entire replacement body in the existing snippetType format. An empty string clears it.
    #[serde(rename = "snippetText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_text: Option<String>,
    /// New email subject; an empty string clears the subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// New Gmail shortcut. Cannot start with + or @. An empty string removes it.
    #[serde(rename = "snippetKeyShortcut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_key_shortcut: Option<String>,
    /// Destination pipeline. Sharing a personal snippet also requires partOfPipeline to be true.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// False makes a shared snippet personal and requires pipelineKey to be omitted or null. True requires pipelineKey.
    #[serde(rename = "partOfPipeline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_of_pipeline: Option<bool>,
}

impl SnippetUpdateBody {
    pub fn builder() -> SnippetUpdateBodyBuilder {
        <SnippetUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SnippetUpdateBodyBuilder {
    snippet_name: Option<String>,
    snippet_text: Option<String>,
    subject: Option<String>,
    snippet_key_shortcut: Option<String>,
    pipeline_key: Option<String>,
    part_of_pipeline: Option<bool>,
}

impl SnippetUpdateBodyBuilder {
    pub fn snippet_name(mut self, value: impl Into<String>) -> Self {
        self.snippet_name = Some(value.into());
        self
    }

    pub fn snippet_text(mut self, value: impl Into<String>) -> Self {
        self.snippet_text = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn snippet_key_shortcut(mut self, value: impl Into<String>) -> Self {
        self.snippet_key_shortcut = Some(value.into());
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

    /// Consumes the builder and constructs a [`SnippetUpdateBody`].
    pub fn build(self) -> Result<SnippetUpdateBody, BuildError> {
        Ok(SnippetUpdateBody {
            snippet_name: self.snippet_name,
            snippet_text: self.snippet_text,
            subject: self.subject,
            snippet_key_shortcut: self.snippet_key_shortcut,
            pipeline_key: self.pipeline_key,
            part_of_pipeline: self.part_of_pipeline,
        })
    }
}

