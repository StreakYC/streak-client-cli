use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod fields;
pub use fields::FieldsClient;
pub mod stages;
pub use stages::StagesClient;
pub struct PipelinesClient {
    pub http_client: HttpClient,
    pub fields: FieldsClient,
    pub stages: StagesClient,
}

impl PipelinesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            fields: FieldsClient::new(config.clone())?,
            stages: StagesClient::new(config.clone())?,
        })
    }

    /// Lists pipelines accessible to the current user.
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
    ///         .pipelines
    ///         .list_pipelines(
    ///             &ListPipelinesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_pipelines(
        &self,
        request: &ListPipelinesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PipelineListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/pipelines",
                None,
                QueryBuilder::new()
                    .serialize("sortBy", request.sort_by.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a basic pipeline.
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
    ///         .pipelines
    ///         .create_pipeline(
    ///             &PipelineCreate {
    ///                 name: "name".to_string(),
    ///                 team_key: "teamKey".to_string(),
    ///                 stages: vec!["stages".to_string()],
    ///                 icon: None,
    ///                 description: None,
    ///                 template_type: None,
    ///                 fields: None,
    ///                 default_permission_set_name: None,
    ///                 sharing_restricted_to_team: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_pipeline(
        &self,
        request: &PipelineCreate,
        options: Option<RequestOptions>,
    ) -> Result<Pipeline, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v2/pipelines",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a pipeline by key.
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
    ///         .pipelines
    ///         .get_pipeline(&"pipelineKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_pipeline(
        &self,
        pipeline_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<Pipeline, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/pipelines/{}", pipeline_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates the supplied Pipeline fields. Omitted fields remain unchanged.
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
    ///         .pipelines
    ///         .update_pipeline(
    ///             &"pipelineKey".to_string(),
    ///             &PipelineUpdate {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_pipeline(
        &self,
        pipeline_key: &str,
        request: &PipelineUpdate,
        options: Option<RequestOptions>,
    ) -> Result<Pipeline, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deletes an empty pipeline.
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
    ///         .pipelines
    ///         .delete_pipeline(&"pipelineKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_pipeline(
        &self,
        pipeline_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v2/pipelines/{}", pipeline_key),
                None,
                None,
                options,
            )
            .await
    }
}
