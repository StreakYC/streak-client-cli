use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct WebhooksClient {
    pub http_client: HttpClient,
}

impl WebhooksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists accessible subscriptions, newest first.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of items to return.
    /// * `page` - Zero-based page number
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
    ///         .webhooks
    ///         .get_web_hooks_for_pipeline(
    ///             &"pipelineKey".to_string(),
    ///             &GetWebHooksForPipelineQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_web_hooks_for_pipeline(
        &self,
        pipeline_key: &str,
        request: &GetWebHooksForPipelineQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WebHookListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/pipelines/{}/webhooks", pipeline_key),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Subscribes to a pipeline event. A body scope that conflicts with the URL returns 400.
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
    ///         .webhooks
    ///         .create_web_hook_for_pipeline(
    ///             &"pipelineKey".to_string(),
    ///             &WebHookCreateBody {
    ///                 event: WebHookEvent::BoxCreate,
    ///                 target_url: "targetUrl".to_string(),
    ///                 pipeline_key: None,
    ///                 team_key: None,
    ///                 token: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_web_hook_for_pipeline(
        &self,
        pipeline_key: &str,
        request: &WebHookCreateBody,
        options: Option<RequestOptions>,
    ) -> Result<WebHook, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/webhooks", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lists accessible subscriptions, newest first. Omit limit to return all results.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of items to return.
    /// * `page` - Zero-based page number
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
    ///         .webhooks
    ///         .get_web_hooks_for_team(
    ///             &"teamKey".to_string(),
    ///             &GetWebHooksForTeamQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_web_hooks_for_team(
        &self,
        team_key: &str,
        request: &GetWebHooksForTeamQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<WebHookListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/teams/{}/webhooks", team_key),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Subscribes to a contact or organization event. A body scope that conflicts with the URL returns 400.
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
    ///         .webhooks
    ///         .create_web_hook_for_team(
    ///             &"teamKey".to_string(),
    ///             &WebHookCreateBody {
    ///                 event: WebHookEvent::BoxCreate,
    ///                 target_url: "targetUrl".to_string(),
    ///                 pipeline_key: None,
    ///                 team_key: None,
    ///                 token: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_web_hook_for_team(
        &self,
        team_key: &str,
        request: &WebHookCreateBody,
        options: Option<RequestOptions>,
    ) -> Result<WebHook, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/teams/{}/webhooks", team_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Subscribes to an event for one pipeline or team.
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
    ///         .webhooks
    ///         .create_web_hook(
    ///             &WebHookCreateBody {
    ///                 event: WebHookEvent::BoxCreate,
    ///                 target_url: "targetUrl".to_string(),
    ///                 pipeline_key: None,
    ///                 team_key: None,
    ///                 token: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_web_hook(
        &self,
        request: &WebHookCreateBody,
        options: Option<RequestOptions>,
    ) -> Result<WebHook, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/webhooks",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a subscription created by the authenticated user, subject to its team or pipeline permissions.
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
    ///         .webhooks
    ///         .get_web_hook(&"webHookKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_web_hook(
        &self,
        web_hook_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<WebHook, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/webhooks/{}", web_hook_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates the destination, token or event. Omitted and null fields remain unchanged; the scope cannot change.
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
    ///         .webhooks
    ///         .update_web_hook(
    ///             &"webHookKey".to_string(),
    ///             &WebHookUpdateBody {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_web_hook(
        &self,
        web_hook_key: &str,
        request: &WebHookUpdateBody,
        options: Option<RequestOptions>,
    ) -> Result<WebHook, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/webhooks/{}", web_hook_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deletes an accessible webhook subscription. A missing subscription returns 404.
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
    ///         .webhooks
    ///         .delete_web_hook(&"webHookKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_web_hook(
        &self,
        web_hook_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/webhooks/{}", web_hook_key),
                None,
                None,
                options,
            )
            .await
    }
}
