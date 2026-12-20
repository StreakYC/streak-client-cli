use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct FieldsClient {
    pub http_client: HttpClient,
}

impl FieldsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns the fields in a pipeline in their stored order.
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
    ///         .fields
    ///         .list(&"pipelineKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        pipeline_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<PipelineField>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/pipelines/{}/fields", pipeline_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a field by its key within a pipeline.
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
    ///         .fields
    ///         .get(&"pipelineKey".to_string(), &"fieldKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        pipeline_key: &str,
        field_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<PipelineField, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/pipelines/{}/fields/{}", pipeline_key, field_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates a field's name, default value, options, or AI settings.
    ///
    /// # Arguments
    ///
    /// * `add_only` - Append dropdown or tag options while retaining existing options. Defaults to false.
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
    ///         .fields
    ///         .update(
    ///             &"pipelineKey".to_string(),
    ///             &"fieldKey".to_string(),
    ///             &PipelineFieldUpdate {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        pipeline_key: &str,
        field_key: &str,
        request: &PipelineFieldUpdate,
        options: Option<RequestOptions>,
    ) -> Result<PipelineField, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/pipelines/{}/fields/{}", pipeline_key, field_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("addOnly", request.add_only.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Deletes a custom field and clears the value from all the pipeline's boxes.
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
    ///         .fields
    ///         .delete(&"pipelineKey".to_string(), &"fieldKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        pipeline_key: &str,
        field_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/pipelines/{}/fields/{}", pipeline_key, field_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Creates a custom field in a pipeline.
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
    ///         .fields
    ///         .create(
    ///             &"pipelineKey".to_string(),
    ///             &PipelineFieldCreate {
    ///                 name: "name".to_string(),
    ///                 r#type: FieldType::TextInput,
    ///                 default_value: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        pipeline_key: &str,
        request: &PipelineFieldCreate,
        options: Option<RequestOptions>,
    ) -> Result<PipelineField, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/fields", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
