//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **API Keys**
//! - **Boxes**
//! - **Users**
//! - **Agents**
//! - **Comments**
//! - **Meetings**
//! - **Tasks**
//! - **Contacts**
//! - **Organizations**
//! - **Pipelines**
//! - **Snippets**
//! - **Webhooks**
//! - **Teams**

use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod agents;
pub mod api_keys;
pub mod boxes;
pub mod comments;
pub mod contacts;
pub mod meetings;
pub mod organizations;
pub mod pipelines;
pub mod snippets;
pub mod tasks;
pub mod teams;
pub mod users;
pub mod webhooks;
pub struct ApiClient {
    pub config: ClientConfig,
    pub http_client: HttpClient,
    pub api_keys: ApiKeysClient,
    pub boxes: BoxesClient,
    pub users: UsersClient,
    pub agents: AgentsClient,
    pub comments: CommentsClient,
    pub meetings: MeetingsClient,
    pub tasks: TasksClient,
    pub contacts: ContactsClient,
    pub organizations: OrganizationsClient,
    pub pipelines: PipelinesClient,
    pub snippets: SnippetsClient,
    pub webhooks: WebhooksClient,
    pub teams: TeamsClient,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            http_client: HttpClient::new(config.clone())?,
            api_keys: ApiKeysClient::new(config.clone())?,
            boxes: BoxesClient::new(config.clone())?,
            users: UsersClient::new(config.clone())?,
            agents: AgentsClient::new(config.clone())?,
            comments: CommentsClient::new(config.clone())?,
            meetings: MeetingsClient::new(config.clone())?,
            tasks: TasksClient::new(config.clone())?,
            contacts: ContactsClient::new(config.clone())?,
            organizations: OrganizationsClient::new(config.clone())?,
            pipelines: PipelinesClient::new(config.clone())?,
            snippets: SnippetsClient::new(config.clone())?,
            webhooks: WebhooksClient::new(config.clone())?,
            teams: TeamsClient::new(config.clone())?,
        })
    }

    /// Searches visible boxes, contacts, and organizations by query, or visible boxes by exact name. Exactly one of query or name must be provided.
    ///
    /// # Arguments
    ///
    /// * `name` - Exact box name to search for.
    /// * `page` - Zero-based page number.
    /// * `pipeline_key` - Pipeline keys to constrain the search to.
    /// * `query` - Full-text query to search across boxes, contacts, and organizations.
    /// * `stage_key` - Stage keys to constrain the search to.
    /// * `team_key` - Team keys to constrain the search to.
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
    ///         .search(
    ///             &SearchQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn search(
        &self,
        request: &SearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SearchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/search",
                None,
                QueryBuilder::new()
                    .serialize("name", request.name.clone())
                    .int("page", request.page.clone())
                    .serialize("pipelineKey", request.pipeline_key.clone())
                    .structured_query("query", request.query.clone())
                    .serialize("stageKey", request.stage_key.clone())
                    .serialize("teamKey", request.team_key.clone())
                    .build(),
                options,
            )
            .await
    }
}

pub use agents::AgentsClient;
pub use api_keys::ApiKeysClient;
pub use boxes::BoxesClient;
pub use comments::CommentsClient;
pub use contacts::ContactsClient;
pub use meetings::MeetingsClient;
pub use organizations::OrganizationsClient;
pub use pipelines::PipelinesClient;
pub use snippets::SnippetsClient;
pub use tasks::TasksClient;
pub use teams::TeamsClient;
pub use users::UsersClient;
pub use webhooks::WebhooksClient;
