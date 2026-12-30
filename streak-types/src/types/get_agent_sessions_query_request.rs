pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getAgentSessions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAgentSessionsQueryRequest {
    /// older lists newest first. newer lists oldest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<GetAgentSessionsRequestDirection>,
    /// Where the first page starts, in epoch milliseconds: sessions that started before it when paging older, at or after it when paging newer. Without it, paging older starts at the newest session and paging newer at the oldest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    /// Lists sessions with at least one invocation matching any of the supplied trigger kinds. Pass a comma-separated list such as SCHEDULE,WEBHOOK or a JSON array such as ["SCHEDULE","WEBHOOK"].
    #[serde(rename = "triggerKinds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_kinds: Option<String>,
    /// Cursor returned by the previous response. Omit or leave empty to start from the beginning.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum number of results to return. Defaults to 100. Values above 500 are capped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl GetAgentSessionsQueryRequest {
    pub fn builder() -> GetAgentSessionsQueryRequestBuilder {
        <GetAgentSessionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAgentSessionsQueryRequestBuilder {
    direction: Option<GetAgentSessionsRequestDirection>,
    start: Option<i64>,
    trigger_kinds: Option<String>,
    cursor: Option<String>,
    limit: Option<i64>,
}

impl GetAgentSessionsQueryRequestBuilder {
    pub fn direction(mut self, value: GetAgentSessionsRequestDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }

    pub fn trigger_kinds(mut self, value: impl Into<String>) -> Self {
        self.trigger_kinds = Some(value.into());
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAgentSessionsQueryRequest`].
    pub fn build(self) -> Result<GetAgentSessionsQueryRequest, BuildError> {
        Ok(GetAgentSessionsQueryRequest {
            direction: self.direction,
            start: self.start,
            trigger_kinds: self.trigger_kinds,
            cursor: self.cursor,
            limit: self.limit,
        })
    }
}

