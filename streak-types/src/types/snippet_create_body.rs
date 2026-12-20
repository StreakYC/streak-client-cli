pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SnippetCreateBody {
    /// Snippet name; must be nonblank and at most 499 characters.
    #[serde(rename = "snippetName")]
    #[serde(default)]
    pub snippet_name: String,
    /// Template body. Use {{contact_givenName|there}} to greet a recipient by first name, falling back to 'there'.
    #[serde(rename = "snippetText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_text: Option<String>,
    /// Use TEXT for plain text or HTML for markup. Defaults to HTML.
    #[serde(rename = "snippetType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_type: Option<String>,
    /// Optional email subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Shortcut to type in Gmail to insert this template. Cannot start with + or @.
    #[serde(rename = "snippetKeyShortcut")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_key_shortcut: Option<String>,
    /// Pipeline to share the snippet with; omit to create a personal snippet.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
}

impl SnippetCreateBody {
    pub fn builder() -> SnippetCreateBodyBuilder {
        <SnippetCreateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SnippetCreateBodyBuilder {
    snippet_name: Option<String>,
    snippet_text: Option<String>,
    snippet_type: Option<String>,
    subject: Option<String>,
    snippet_key_shortcut: Option<String>,
    pipeline_key: Option<String>,
}

impl SnippetCreateBodyBuilder {
    pub fn snippet_name(mut self, value: impl Into<String>) -> Self {
        self.snippet_name = Some(value.into());
        self
    }

    pub fn snippet_text(mut self, value: impl Into<String>) -> Self {
        self.snippet_text = Some(value.into());
        self
    }

    pub fn snippet_type(mut self, value: impl Into<String>) -> Self {
        self.snippet_type = Some(value.into());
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

    /// Consumes the builder and constructs a [`SnippetCreateBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`snippet_name`](SnippetCreateBodyBuilder::snippet_name)
    pub fn build(self) -> Result<SnippetCreateBody, BuildError> {
        Ok(SnippetCreateBody {
            snippet_name: self.snippet_name.ok_or_else(|| BuildError::missing_field("snippet_name"))?,
            snippet_text: self.snippet_text,
            snippet_type: self.snippet_type,
            subject: self.subject,
            snippet_key_shortcut: self.snippet_key_shortcut,
            pipeline_key: self.pipeline_key,
        })
    }
}

