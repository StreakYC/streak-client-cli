use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct SnippetsClient {
    pub http_client: HttpClient,
}

impl SnippetsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Lists snippets shared with a pipeline, newest first. Omit limit to return all results.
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
    ///         .snippets
    ///         .list_pipeline_snippets(
    ///             &"pipelineKey".to_string(),
    ///             &ListPipelineSnippetsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_pipeline_snippets(
        &self,
        pipeline_key: &str,
        request: &ListPipelineSnippetsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SnippetListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/pipelines/{}/snippets", pipeline_key),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Lists accessible personal and shared snippets, newest first. Query searches names and shortcuts ignoring case. Omit limit to return all results.
    ///
    /// # Arguments
    ///
    /// * `query` - Text to find in snippet names or shortcuts.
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
    ///         .snippets
    ///         .list_snippets(
    ///             &ListSnippetsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_snippets(
        &self,
        request: &ListSnippetsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SnippetListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/snippets",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a personal snippet, or shares it with the specified pipeline.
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
    ///         .snippets
    ///         .create_snippet(
    ///             &SnippetCreateBody {
    ///                 snippet_name: "snippetName".to_string(),
    ///                 snippet_text: None,
    ///                 snippet_type: None,
    ///                 subject: None,
    ///                 snippet_key_shortcut: None,
    ///                 pipeline_key: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_snippet(
        &self,
        request: &SnippetCreateBody,
        options: Option<RequestOptions>,
    ) -> Result<Snippet, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/snippets",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a personal or shared snippet the user can access.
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
    ///         .snippets
    ///         .get_snippet(&"snippetKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_snippet(
        &self,
        snippet_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<Snippet, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/snippets/{}", snippet_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates the supplied fields, leaving omitted or null fields unchanged. The body format stays unchanged. Changing sharing can change the snippet key; use the key in the response.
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
    ///         .snippets
    ///         .update_snippet(
    ///             &"snippetKey".to_string(),
    ///             &SnippetUpdateBody {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_snippet(
        &self,
        snippet_key: &str,
        request: &SnippetUpdateBody,
        options: Option<RequestOptions>,
    ) -> Result<Snippet, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/snippets/{}", snippet_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deletes a snippet the user has permission to update.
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
    ///         .snippets
    ///         .delete_snippet(&"snippetKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_snippet(
        &self,
        snippet_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/snippets/{}", snippet_key),
                None,
                None,
                options,
            )
            .await
    }
}
