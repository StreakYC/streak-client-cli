pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getTimeline
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetTimelineQueryRequest {
    /// Chronological order: Descending (default) or Ascending, case insensitive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<GetTimelineRequestDirection>,
    /// JSON array of activity filters: CALL_LOGS, COMMENTS, FILES, EMAILS, HANGOUTS_CHAT, MEETING_NOTES, CALENDAR_EVENTS, NEWSFEED_BOX_CREATION_MOVE, NEWSFEED_BOX_EDIT, AGENT_RUNS. Omit for all supported activity; an empty array returns none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<String>,
    /// Opaque continuation token returned as nextPage. It preserves the original limit, direction, start, and filters. Send it without those other parameters.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<ComRewardlyMailfooBoxTimelineToken>,
    /// Number of items to return. Default: 100000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetTimelineQueryRequest {
    pub fn builder() -> GetTimelineQueryRequestBuilder {
        <GetTimelineQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetTimelineQueryRequestBuilder {
    direction: Option<GetTimelineRequestDirection>,
    filters: Option<String>,
    next_page: Option<ComRewardlyMailfooBoxTimelineToken>,
    limit: Option<i64>,
}

impl GetTimelineQueryRequestBuilder {
    pub fn direction(mut self, value: GetTimelineRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn filters(mut self, value: impl Into<String>) -> Self {
        self.filters = Some(value.into());
        self
    }

    pub fn next_page(mut self, value: ComRewardlyMailfooBoxTimelineToken) -> Self {
        self.next_page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetTimelineQueryRequest`].
    pub fn build(self) -> Result<GetTimelineQueryRequest, BuildError> {
        Ok(GetTimelineQueryRequest {
            direction: self.direction,
            filters: self.filters,
            next_page: self.next_page,
            limit: self.limit,
        })
    }
}

