pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of box activity, with related items grouped under their parent.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxTimeline {
    /// Opaque continuation token. Pass it as nextPage without other timeline parameters.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<String>,
    /// Activity entries in the requested chronological order.
    #[serde(default)]
    pub entries: Vec<BoxTimelineEntry>,
}

impl BoxTimeline {
    pub fn builder() -> BoxTimelineBuilder {
        <BoxTimelineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxTimelineBuilder {
    next_page: Option<String>,
    entries: Option<Vec<BoxTimelineEntry>>,
}

impl BoxTimelineBuilder {
    pub fn next_page(mut self, value: impl Into<String>) -> Self {
        self.next_page = Some(value.into());
        self
    }

    pub fn entries(mut self, value: Vec<BoxTimelineEntry>) -> Self {
        self.entries = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxTimeline`].
    /// This method will fail if any of the following fields are not set:
    /// - [`entries`](BoxTimelineBuilder::entries)
    pub fn build(self) -> Result<BoxTimeline, BuildError> {
        Ok(BoxTimeline {
            next_page: self.next_page,
            entries: self.entries.ok_or_else(|| BuildError::missing_field("entries"))?,
        })
    }
}
