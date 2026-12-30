pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BoxUpdateBody {
    /// Box notes. An empty string clears the notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Stage key in the pipeline. Omit to keep the current or default stage.
    #[serde(rename = "stageKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_key: Option<String>,
    /// Custom field values keyed by field key. Null entries leave fields unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<HashMap<String, Option<BoxFieldInput>>>,
    /// Replaces the list of users in the box's Assigned To column. Identify each user by userKey or email. Send [] to clear all assignees. Omit to assign the creator on create or keep the current assignees on update.
    #[serde(rename = "assignedTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned_to: Option<Vec<AssigneeInput>>,
    /// Linked boxes. An empty list removes all links.
    #[serde(rename = "linkedBoxKeys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_box_keys: Option<Vec<String>>,
    /// Users following the box. An empty list removes all followers.
    #[serde(rename = "followerKeys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follower_keys: Option<Vec<String>>,
    /// Contacts linked to the box. An empty list removes all contacts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<Vec<BoxContactLinkBody>>,
    /// Organizations linked to the box. An empty list removes all organizations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<Vec<BoxOrganizationLinkBody>>,
    /// Box name. Empty or omitted values leave the name unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Destination pipeline key when moving a box.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Override blocking box validation rules when the current user has permission.
    #[serde(rename = "overrideValidator")]
    #[serde(skip)]
    pub override_validator: Option<bool>,
}

impl BoxUpdateBody {
    pub fn builder() -> BoxUpdateBodyBuilder {
        <BoxUpdateBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxUpdateBodyBuilder {
    notes: Option<String>,
    stage_key: Option<String>,
    fields: Option<HashMap<String, Option<BoxFieldInput>>>,
    assigned_to: Option<Vec<AssigneeInput>>,
    linked_box_keys: Option<Vec<String>>,
    follower_keys: Option<Vec<String>>,
    contacts: Option<Vec<BoxContactLinkBody>>,
    organizations: Option<Vec<BoxOrganizationLinkBody>>,
    name: Option<String>,
    pipeline_key: Option<String>,
    override_validator: Option<bool>,
}

impl BoxUpdateBodyBuilder {
    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn stage_key(mut self, value: impl Into<String>) -> Self {
        self.stage_key = Some(value.into());
        self
    }

    pub fn fields(mut self, value: HashMap<String, Option<BoxFieldInput>>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn assigned_to(mut self, value: Vec<AssigneeInput>) -> Self {
        self.assigned_to = Some(value);
        self
    }

    pub fn linked_box_keys(mut self, value: Vec<String>) -> Self {
        self.linked_box_keys = Some(value);
        self
    }

    pub fn follower_keys(mut self, value: Vec<String>) -> Self {
        self.follower_keys = Some(value);
        self
    }

    pub fn contacts(mut self, value: Vec<BoxContactLinkBody>) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn organizations(mut self, value: Vec<BoxOrganizationLinkBody>) -> Self {
        self.organizations = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn override_validator(mut self, value: bool) -> Self {
        self.override_validator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxUpdateBody`].
    pub fn build(self) -> Result<BoxUpdateBody, BuildError> {
        Ok(BoxUpdateBody {
            notes: self.notes,
            stage_key: self.stage_key,
            fields: self.fields,
            assigned_to: self.assigned_to,
            linked_box_keys: self.linked_box_keys,
            follower_keys: self.follower_keys,
            contacts: self.contacts,
            organizations: self.organizations,
            name: self.name,
            pipeline_key: self.pipeline_key,
            override_validator: self.override_validator,
        })
    }
}

