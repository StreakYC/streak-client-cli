pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Email content with variables written as {{name}} or {{name|default}}. Values are left unfilled.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SnippetTemplate {
    /// Subject with normalized placeholders, if set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// HTML for a formatted draft. Placeholders in links stay URL-encoded.
    #[serde(rename = "bodyHtml")]
    #[serde(default)]
    pub body_html: String,
    /// Plain text for reading or summarizing the message without HTML markup.
    #[serde(rename = "bodyText")]
    #[serde(default)]
    pub body_text: String,
    /// Distinct variable names in the subject and body, including links, sorted and without default values.
    #[serde(default)]
    pub variables: Vec<String>,
}

impl SnippetTemplate {
    pub fn builder() -> SnippetTemplateBuilder {
        <SnippetTemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SnippetTemplateBuilder {
    subject: Option<String>,
    body_html: Option<String>,
    body_text: Option<String>,
    variables: Option<Vec<String>>,
}

impl SnippetTemplateBuilder {
    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn body_html(mut self, value: impl Into<String>) -> Self {
        self.body_html = Some(value.into());
        self
    }

    pub fn body_text(mut self, value: impl Into<String>) -> Self {
        self.body_text = Some(value.into());
        self
    }

    pub fn variables(mut self, value: Vec<String>) -> Self {
        self.variables = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SnippetTemplate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body_html`](SnippetTemplateBuilder::body_html)
    /// - [`body_text`](SnippetTemplateBuilder::body_text)
    /// - [`variables`](SnippetTemplateBuilder::variables)
    pub fn build(self) -> Result<SnippetTemplate, BuildError> {
        Ok(SnippetTemplate {
            subject: self.subject,
            body_html: self.body_html.ok_or_else(|| BuildError::missing_field("body_html"))?,
            body_text: self.body_text.ok_or_else(|| BuildError::missing_field("body_text"))?,
            variables: self.variables.ok_or_else(|| BuildError::missing_field("variables"))?,
        })
    }
}
