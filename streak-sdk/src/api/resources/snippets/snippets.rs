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

    /// Lists the reusable email templates shared with one pipeline, newest first. Use this to find a team's standard replies, such as a sales follow-up or a candidate invitation. Personal snippets and templates from other pipelines are excluded. Results include the original email body. Use limit to keep responses small. Start at page 0 and increment page with the same limit while hasNextPage is true. Omitting limit returns every match.
    ///
    /// # Arguments
    ///
    /// * `pipeline_key` - Key of the pipeline whose shared templates to list.
    /// * `include_template` - Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText.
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
                    .bool("includeTemplate", request.include_template.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Finds reusable Gmail templates in the user's personal snippets and pipelines they can access. Search by name, shortcut or a phrase from the email. Name and shortcut matches come first, then subject matches, then body matches. Use the returned key to read, edit or delete a snippet. Use limit to keep responses small. Start at page 0 and increment page with the same limit while hasNextPage is true. Omitting limit returns every match.
    ///
    /// # Arguments
    ///
    /// * `include_template` - Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText.
    /// * `query` - Case-insensitive text to find in names, shortcuts, subjects or visible email text. Omit to list snippets newest first.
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
                    .bool("includeTemplate", request.include_template.clone())
                    .structured_query("query", request.query.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Saves a reusable email template for Gmail, such as a follow-up or introduction. Give it a name so the user can find it, and optionally a shortcut to insert it while composing. The subject and body can contain variables for personalization. Omit pipelineKey for a personal snippet or supply it to share with that pipeline. Each call creates a separate template and sends no email.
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

    /// Reads a saved Gmail template. Use template.bodyText to read the message, template.bodyHtml for a formatted draft and snippetText to edit the saved body in its original format. Check template.variables for placeholders to fill when drafting. For example, in 'Hi {{contact_givenName|there}}', use the contact's first name if known or 'there' otherwise. Reading a snippet leaves the placeholders intact and sends no email.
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

    /// Edits a saved Gmail template for future use. Changes to a shared snippet affect everyone using it in the pipeline. Omitted or null fields keep their values. To edit the body, read the snippet first and replace snippetText in its existing format. To share it, set partOfPipeline to true and supply pipelineKey. To make it personal, set partOfPipeline to false and omit pipelineKey. Changing sharing can change the snippet key. Use the key in the response for subsequent calls.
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

    /// Deletes a saved email template the user can edit. Deleting a shared snippet removes it for everyone who uses it in that pipeline. To keep the template for personal use, change its sharing instead. Deleting a snippet leaves previously sent emails intact.
    ///
    /// # Arguments
    ///
    /// * `snippet_key` - Key of the saved template to delete.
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
