use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AgentsClient {
    pub http_client: HttpClient,
}

impl AgentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists the agent's sessions a page at a time. Pass the returned nextCursor or previousCursor as cursor to get the next or previous page with the same direction and trigger kinds. A cursor can't be combined with start, direction, or triggerKinds.
    ///
    /// # Arguments
    ///
    /// * `direction` - older lists newest first. newer lists oldest first.
    /// * `start` - Where the first page starts, in epoch milliseconds: sessions that started before it when paging older, at or after it when paging newer. Without it, paging older starts at the newest session and paging newer at the oldest.
    /// * `trigger_kinds` - Lists sessions with at least one invocation matching any of the supplied trigger kinds. Pass a comma-separated list such as SCHEDULE,WEBHOOK or a JSON array such as ["SCHEDULE","WEBHOOK"].
    /// * `cursor` - Cursor returned by the previous response. Omit or leave empty to start from the beginning.
    /// * `limit` - Maximum number of results to return. Defaults to 100. Values above 500 are capped.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use streak_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = StreakClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .get_agent_sessions(
    ///             &"agentUserKey".to_string(),
    ///             &GetAgentSessionsQueryRequest {
    ///                 start: Some(1646870400000),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_agent_sessions(
        &self,
        agent_user_key: &str,
        request: &GetAgentSessionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AgentSessionList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/agents/{}/sessions", agent_user_key),
                None,
                QueryBuilder::new()
                    .serialize("direction", request.direction.clone())
                    .int("start", request.start.clone())
                    .serialize("triggerKinds", request.trigger_kinds.clone())
                    .string("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the session summary, changes, invocation inputs and transcript. Requires read access to the agent and every box referenced by its invocations.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use streak_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = StreakClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .get_session(&"sessionId".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_session(
        &self,
        session_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AgentSessionDetail, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/sessions/{}", session_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns each agent's assigned box count, session counts for the past seven days and latest session start across all time.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use streak_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = StreakClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .get_team_agent_stats(&"teamKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_team_agent_stats(
        &self,
        team_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<AgentStatsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/teams/{}/agents/stats", team_key),
                None,
                None,
                options,
            )
            .await
    }
}
