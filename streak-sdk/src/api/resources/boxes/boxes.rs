use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BoxesClient {
    pub http_client: HttpClient,
}

impl BoxesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a box by key, including its custom fields, linked records and activity statistics.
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
    ///     client.boxes.get_box(&"boxKey".to_string(), None).await;
    /// }
    /// ```
    pub async fn get_box(
        &self,
        box_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<Box_, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/boxes/{}", box_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Applies the supplied properties to a box. Omitted or null properties leave values unchanged.
    ///
    /// # Arguments
    ///
    /// * `override_validator` - Override blocking box validation rules when the current user has permission.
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
    ///         .boxes
    ///         .update_box(
    ///             &"boxKey".to_string(),
    ///             &BoxUpdateBody {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_box(
        &self,
        box_key: &str,
        request: &BoxUpdateBody,
        options: Option<RequestOptions>,
    ) -> Result<Box_, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/boxes/{}", box_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("overrideValidator", request.override_validator.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Deletes a box and all of its contents. Leaves linked boxes, contacts and orgs untouched.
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
    ///     client.boxes.delete_box(&"boxKey".to_string(), None).await;
    /// }
    /// ```
    pub async fn delete_box(
        &self,
        box_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/boxes/{}", box_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the box's custom field values in pipeline field order. Unset values are omitted.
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
    ///         .boxes
    ///         .list_box_fields(&"boxKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn list_box_fields(
        &self,
        box_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<BoxField>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/boxes/{}/fields", box_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Sets the supplied custom fields. Null or omitted values clear fields. Date values in this legacy response are epoch-millisecond strings.
    ///
    /// # Arguments
    ///
    /// * `override_validator` - Override blocking box validation rules when the current user has permission.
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
    ///         .boxes
    ///         .update_fields(
    ///             &"boxKey".to_string(),
    ///             &UpdateFieldsRequest {
    ///                 body: vec![BoxFieldBatchUpdateBody {
    ///                     key: "key".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 override_validator: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_fields(
        &self,
        box_key: &str,
        request: &UpdateFieldsRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<BoxField>, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/boxes/{}/fields", box_key),
                Some(serde_json::to_value(&request.body).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("overrideValidator", request.override_validator.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns one custom field value from a box. An unset value is omitted.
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
    ///         .boxes
    ///         .get_box_field(&"boxKey".to_string(), &"fieldKey".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_box_field(
        &self,
        box_key: &str,
        field_key: &str,
        options: Option<RequestOptions>,
    ) -> Result<BoxField, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/boxes/{}/fields/{}", box_key, field_key),
                None,
                None,
                options,
            )
            .await
    }

    /// Sets a custom field value. Omit value or send null to clear the field.
    ///
    /// # Arguments
    ///
    /// * `override_validator` - Override blocking box validation rules when the current user has permission.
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
    ///         .boxes
    ///         .update_field(
    ///             &"boxKey".to_string(),
    ///             &"fieldKey".to_string(),
    ///             &BoxFieldUpdateBody {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_field(
        &self,
        box_key: &str,
        field_key: &str,
        request: &BoxFieldUpdateBody,
        options: Option<RequestOptions>,
    ) -> Result<BoxField, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/boxes/{}/fields/{}", box_key, field_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("overrideValidator", request.override_validator.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the box as one markdown document: an overview, its columns, contacts, organizations, linked boxes, tasks and pipeline, followed by its timeline. Email attachments and files in the timeline carry a download link when Streak can serve the file. Drive folders and forms never have one. A Drive link downloads Google Docs, Slides and Drawings as PDF and Google Sheets as XLSX, and returns HTTP 413 for a file larger than 25 MB. Anyone with a link can download the file without signing in, for 48 hours after this response. Every timestamp is ISO-8601 UTC. The document's structure is best-effort and may change; use the JSON endpoints for a stable contract.
    ///
    /// # Arguments
    ///
    /// * `max_tokens` - A token cap for the entire document, counted with OpenAI's o200k_base encoding. It covers the box sections first, then uses the remaining tokens for the timeline. A marker shows where entries were left out. If the box does not fit under the cap, a 400 error shows the minimum it needs. Omit the cap to return the full box.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Text response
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
    ///         .boxes
    ///         .get_box_markdown(
    ///             &"boxKey".to_string(),
    ///             &GetBoxMarkdownQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_box_markdown(
        &self,
        box_key: &str,
        request: &GetBoxMarkdownQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<String, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/boxes/{}/md", box_key),
                None,
                QueryBuilder::new()
                    .serialize("maxTokens", request.max_tokens.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns boxes recently viewed by the current user, most recently viewed first. Only accessible boxes are returned, so permission filtering may reduce the number of results. Limits above 20 are clamped to 20.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of items to return. Default: 5, Maximum: 20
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
    ///         .boxes
    ///         .get_recent_boxes(
    ///             &GetRecentBoxesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_recent_boxes(
        &self,
        request: &GetRecentBoxesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/boxes/recent",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns accessible boxes viewed by teammates in the last seven days, ordered by the number of distinct viewers. The current user's views are excluded. Limits above 20 are clamped to 20.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of items to return. Default: 10, Maximum: 20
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
    ///         .boxes
    ///         .get_trending_boxes(
    ///             &GetTrendingBoxesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_trending_boxes(
        &self,
        request: &GetTrendingBoxesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TrendingBoxListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v2/boxes/trending",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns activity visible to the current user. Items are newest first by default. Replies and attachments are grouped under their parent. Use nextPage alone to continue a page with the same filters and order.
    ///
    /// # Arguments
    ///
    /// * `direction` - Chronological order: Descending (default) or Ascending, case insensitive.
    /// * `filters` - JSON array of activity filters: CALL_LOGS, COMMENTS, FILES, EMAILS, HANGOUTS_CHAT, MEETING_NOTES, CALENDAR_EVENTS, NEWSFEED_BOX_CREATION_MOVE, NEWSFEED_BOX_EDIT, AGENT_RUNS. Omit for all supported activity; an empty array returns none.
    /// * `next_page` - Opaque continuation token returned as nextPage. It preserves the original limit, direction, start, and filters. Send it without those other parameters.
    /// * `limit` - Number of items to return. Default: 100000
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
    ///         .boxes
    ///         .get_timeline(
    ///             &"boxKey".to_string(),
    ///             &GetTimelineQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_timeline(
        &self,
        box_key: &str,
        request: &GetTimelineQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxTimeline, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/boxes/{}/timeline", box_key),
                None,
                QueryBuilder::new()
                    .serialize("direction", request.direction.clone())
                    .serialize("filters", request.filters.clone())
                    .serialize("nextPage", request.next_page.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns accessible boxes linked to a contact. Pass the returned cursor to continue. hasNextPage indicates whether a continuation cursor is available, even if permission filtering leaves the results empty.
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor returned by the previous response. Omit or leave empty to start from the beginning.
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
    ///         .boxes
    ///         .list_contact_boxes(
    ///             &"contactKey".to_string(),
    ///             &ListContactBoxesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_contact_boxes(
        &self,
        contact_key: &str,
        request: &ListContactBoxesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/contacts/{}/boxes", contact_key),
                None,
                QueryBuilder::new()
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns accessible boxes linked to an organization. Pass the returned cursor to continue. hasNextPage indicates whether a continuation cursor is available, even if permission filtering leaves the results empty.
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor returned by the previous response. Omit or leave empty to start from the beginning.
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
    ///         .boxes
    ///         .list_organization_boxes(
    ///             &"organizationKey".to_string(),
    ///             &ListOrganizationBoxesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_organization_boxes(
        &self,
        organization_key: &str,
        request: &ListOrganizationBoxesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/organizations/{}/boxes", organization_key),
                None,
                QueryBuilder::new()
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns boxes the current user can read in a pipeline. Omit limit to return all matching boxes. Pagination is applied before permission filtering.
    ///
    /// # Arguments
    ///
    /// * `assigned_to_key` - Only return boxes assigned to this user. Assigned-only access always limits results to the current user.
    /// * `sort_by` - Sort order; defaults to creationTimestamp.
    /// * `stage_key` - Only return boxes in this stage.
    /// * `limit` - Number of items to return. Maximum: 1000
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
    ///         .boxes
    ///         .list_boxes(
    ///             &"pipelineKey".to_string(),
    ///             &ListBoxesQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_boxes(
        &self,
        pipeline_key: &str,
        request: &ListBoxesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponseWithPaging, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/pipelines/{}/boxes", pipeline_key),
                None,
                QueryBuilder::new()
                    .serialize("assignedToKey", request.assigned_to_key.clone())
                    .serialize("sortBy", request.sort_by.clone())
                    .serialize("stageKey", request.stage_key.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a box in the specified pipeline
    ///
    /// # Arguments
    ///
    /// * `override_validator` - Override blocking box validation rules when the current user has permission.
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
    ///         .boxes
    ///         .create_box(
    ///             &"pipelineKey".to_string(),
    ///             &BoxCreateBody {
    ///                 name: "name".to_string(),
    ///                 override_validator: None,
    ///                 notes: None,
    ///                 stage_key: None,
    ///                 fields: None,
    ///                 assigned_to_sharing_entries: None,
    ///                 linked_box_keys: None,
    ///                 follower_keys: None,
    ///                 contacts: None,
    ///                 organizations: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_box(
        &self,
        pipeline_key: &str,
        request: &BoxCreateBody,
        options: Option<RequestOptions>,
    ) -> Result<Box_, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/boxes", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("overrideValidator", request.override_validator.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Deletes the supplied boxes and their related records. Duplicate keys and missing boxes are ignored.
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
    ///         .boxes
    ///         .batch_delete_boxes(
    ///             &"pipelineKey".to_string(),
    ///             &vec!["string".to_string()],
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn batch_delete_boxes(
        &self,
        pipeline_key: &str,
        request: &Vec<String>,
        options: Option<RequestOptions>,
    ) -> Result<OperationResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/boxes/batch/delete", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns boxes for the supplied keys. Missing or inaccessible boxes are omitted. All boxes must belong to the pipeline in the URL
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
    ///         .boxes
    ///         .batch_get_boxes(
    ///             &"pipelineKey".to_string(),
    ///             &vec!["string".to_string()],
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn batch_get_boxes(
        &self,
        pipeline_key: &str,
        request: &Vec<String>,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/boxes/batch/get", pipeline_key),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Updates the supplied boxes in a pipeline. Every box must exist and be editable by the current user.
    ///
    /// # Arguments
    ///
    /// * `override_validator` - Override blocking box validation rules when the current user has permission.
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
    ///         .boxes
    ///         .batch_update_boxes(
    ///             &"pipelineKey".to_string(),
    ///             &BatchUpdateBoxesRequest {
    ///                 body: vec![BoxBatchUpdateBody {
    ///                     box_key: "boxKey".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 override_validator: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn batch_update_boxes(
        &self,
        pipeline_key: &str,
        request: &BatchUpdateBoxesRequest,
        options: Option<RequestOptions>,
    ) -> Result<BoxListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/pipelines/{}/boxes/batch/update", pipeline_key),
                Some(serde_json::to_value(&request.body).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .bool("overrideValidator", request.override_validator.clone())
                    .build(),
                options,
            )
            .await
    }
}
