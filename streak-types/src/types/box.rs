pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A box in a Streak pipeline, including its fields, linked records and activity statistics.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Box_ {
    /// Time this box was last persisted, in epoch milliseconds.
    #[serde(rename = "lastSavedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_saved_timestamp: Option<i64>,
    /// Key of the pipeline containing this box.
    #[serde(rename = "pipelineKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_key: Option<String>,
    /// Creator key for this box.
    #[serde(rename = "creatorKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_key: Option<String>,
    /// Creation timestamp for this box, in epoch milliseconds.
    #[serde(rename = "creationTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_timestamp: Option<i64>,
    /// Last updated timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated_timestamp: Option<i64>,
    /// Last email updated timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastEmailUpdatedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_updated_timestamp: Option<i64>,
    /// Last stage change timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastStageChangeTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_stage_change_timestamp: Option<i64>,
    /// Last comment timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastCommentTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_comment_timestamp: Option<i64>,
    /// Last email from for this box.
    #[serde(rename = "lastEmailFrom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_from: Option<String>,
    /// First email from for this box.
    #[serde(rename = "firstEmailFrom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_email_from: Option<String>,
    /// Total number of emails for this box.
    #[serde(rename = "totalNumberOfEmails")]
    #[serde(default)]
    pub total_number_of_emails: i64,
    /// Total number of sent emails for this box.
    #[serde(rename = "totalNumberOfSentEmails")]
    #[serde(default)]
    pub total_number_of_sent_emails: i64,
    /// Total number of last sent email views for this box.
    #[serde(rename = "totalNumberOfLastSentEmailViews")]
    #[serde(default)]
    pub total_number_of_last_sent_email_views: i64,
    /// Total number of last sent email links clicks for this box.
    #[serde(rename = "totalNumberOfLastSentEmailLinksClicks")]
    #[serde(default)]
    pub total_number_of_last_sent_email_links_clicks: i64,
    /// Total number of sent emails views for this box.
    #[serde(rename = "totalNumberOfSentEmailsViews")]
    #[serde(default)]
    pub total_number_of_sent_emails_views: i64,
    /// Total number of received emails for this box.
    #[serde(rename = "totalNumberOfReceivedEmails")]
    #[serde(default)]
    pub total_number_of_received_emails: i64,
    /// First email timestamp for this box, in epoch milliseconds.
    #[serde(rename = "firstEmailTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_email_timestamp: Option<i64>,
    /// First email sent timestamp for this box, in epoch milliseconds.
    #[serde(rename = "firstEmailSentTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_email_sent_timestamp: Option<i64>,
    /// First email received timestamp for this box, in epoch milliseconds.
    #[serde(rename = "firstEmailReceivedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_email_received_timestamp: Option<i64>,
    /// Last email sent timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastEmailSentTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_sent_timestamp: Option<i64>,
    /// Last email received timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastEmailReceivedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_email_received_timestamp: Option<i64>,
    /// Display name of the box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Free-form notes saved on the box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Generated summary snippet for the box.
    #[serde(rename = "summarySnippet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_snippet: Option<String>,
    /// Users assigned directly to this box in the Assigned To column. Each entry includes userKey and, when available, email. Assignments on tasks are separate.
    #[serde(rename = "assignedTo")]
    #[serde(default)]
    pub assigned_to: Vec<UserBrief>,
    /// Creator sharing entry for this box.
    #[serde(rename = "creatorSharingEntry")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_sharing_entry: Option<UserBrief>,
    /// Follower sharing entries for this box.
    #[serde(rename = "followerSharingEntries")]
    #[serde(default)]
    pub follower_sharing_entries: Vec<UserBrief>,
    /// Key of the box stage within its pipeline.
    #[serde(rename = "stageKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_key: Option<String>,
    /// Follower keys for this box.
    #[serde(rename = "followerKeys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follower_keys: Option<Vec<String>>,
    /// Linked box keys for this box.
    #[serde(rename = "linkedBoxKeys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_box_keys: Option<Vec<String>>,
    /// Contacts linked to the box, including starring and autoboxing details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<Vec<BoxContactsItem>>,
    /// Organizations linked to the box, including starring and autoboxing details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organizations: Option<Vec<BoxOrganizationsItem>>,
    /// Email addresses extracted from the box emails.
    #[serde(rename = "emailAddressesAutoExtracted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_addresses_auto_extracted: Option<Vec<String>>,
    /// Email addresses excluded from the composed box email list.
    #[serde(rename = "emailAddressesBlacklist")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_addresses_blacklist: Option<Vec<String>>,
    /// Extracted email addresses after excluding the blacklist.
    #[serde(rename = "emailAddresses")]
    #[serde(default)]
    pub email_addresses: Vec<String>,
    /// Task complete count for this box.
    #[serde(rename = "taskCompleteCount")]
    #[serde(default)]
    pub task_complete_count: i64,
    /// Task incomplete count for this box.
    #[serde(rename = "taskIncompleteCount")]
    #[serde(default)]
    pub task_incomplete_count: i64,
    /// Task overdue count for this box.
    #[serde(rename = "taskOverdueCount")]
    #[serde(default)]
    pub task_overdue_count: i64,
    /// User keys for everyone assigned to a task on this box, including completed tasks.
    #[serde(rename = "taskAssigneeKeySet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_assignee_key_set: Option<Vec<String>>,
    /// Soonest task due date for this box, in epoch milliseconds.
    #[serde(rename = "soonestTaskDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soonest_task_due_date: Option<i64>,
    /// Earliest overdue task due date for this box, in epoch milliseconds.
    #[serde(rename = "earliestOverdueTaskDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub earliest_overdue_task_due_date: Option<i64>,
    /// User keys for everyone assigned to an overdue task on this box.
    #[serde(rename = "overdueTaskAssigneeKeySet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdue_task_assignee_key_set: Option<Vec<String>>,
    /// User keys for everyone assigned to an incomplete task on this box.
    #[serde(rename = "incompleteTaskAssigneeKeySet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incomplete_task_assignee_key_set: Option<Vec<String>>,
    /// Users assigned to one or more tasks on this box. For the box's own assignees, see assignedTo.
    #[serde(rename = "taskAssigneeSharingEntrySet")]
    #[serde(default)]
    pub task_assignee_sharing_entry_set: Vec<UserBrief>,
    /// Users assigned to one or more overdue tasks on this box.
    #[serde(rename = "overdueTaskAssigneeSharingEntrySet")]
    #[serde(default)]
    pub overdue_task_assignee_sharing_entry_set: Vec<UserBrief>,
    /// Users assigned to one or more incomplete tasks on this box.
    #[serde(rename = "incompleteTaskAssigneeSharingEntrySet")]
    #[serde(default)]
    pub incomplete_task_assignee_sharing_entry_set: Vec<UserBrief>,
    /// Fraction of box tasks that are complete; zero when there are no tasks.
    #[serde(rename = "taskPercentageComplete")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub task_percentage_complete: f64,
    /// Task total for this box.
    #[serde(rename = "taskTotal")]
    #[serde(default)]
    pub task_total: i64,
    /// Creation source type for this box.
    #[serde(rename = "creationSourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_source_type: Option<String>,
    /// Call log count for this box.
    #[serde(rename = "callLogCount")]
    #[serde(default)]
    pub call_log_count: i64,
    /// Meeting notes count for this box.
    #[serde(rename = "meetingNotesCount")]
    #[serde(default)]
    pub meeting_notes_count: i64,
    /// Most recent call log timestamp for this box, in epoch milliseconds.
    #[serde(rename = "mostRecentCallLogTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_call_log_timestamp: Option<i64>,
    /// Most recent meeting notes timestamp for this box, in epoch milliseconds.
    #[serde(rename = "mostRecentMeetingNotesTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_meeting_notes_timestamp: Option<i64>,
    /// Number of meetings and synced calendar events for this box, excluding no-shows.
    #[serde(rename = "eventCount")]
    #[serde(default)]
    pub event_count: i64,
    /// Earliest past meeting or calendar event for this box, in epoch milliseconds.
    #[serde(rename = "firstEventTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_event_timestamp: Option<i64>,
    /// Most recent past meeting or calendar event for this box, in epoch milliseconds.
    #[serde(rename = "lastEventTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_event_timestamp: Option<i64>,
    /// Next upcoming meeting or calendar event for this box, in epoch milliseconds.
    #[serde(rename = "nextEventTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_event_timestamp: Option<i64>,
    /// Most recent last sent email views timestamp for this box, in epoch milliseconds.
    #[serde(rename = "mostRecentLastSentEmailViewsTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_last_sent_email_views_timestamp: Option<i64>,
    /// Most recent last sent email link clicked timestamp for this box, in epoch milliseconds.
    #[serde(rename = "mostRecentLastSentEmailLinkClickedTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_last_sent_email_link_clicked_timestamp: Option<i64>,
    /// Most recent sent emails views timestamp for this box, in epoch milliseconds.
    #[serde(rename = "mostRecentSentEmailsViewsTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most_recent_sent_emails_views_timestamp: Option<i64>,
    /// First call log timestamp for this box, in epoch milliseconds.
    #[serde(rename = "firstCallLogTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_call_log_timestamp: Option<i64>,
    /// First meeting notes timestamp for this box, in epoch milliseconds.
    #[serde(rename = "firstMeetingNotesTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_meeting_notes_timestamp: Option<i64>,
    /// Total call log duration for this box.
    #[serde(rename = "totalCallLogDuration")]
    #[serde(default)]
    pub total_call_log_duration: i64,
    /// Total meeting notes duration for this box.
    #[serde(rename = "totalMeetingNotesDuration")]
    #[serde(default)]
    pub total_meeting_notes_duration: i64,
    /// Last touchpoint timestamp for this box, in epoch milliseconds.
    #[serde(rename = "lastTouchpointTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_touchpoint_timestamp: Option<i64>,
    /// Last touchpoint type for this box.
    #[serde(rename = "lastTouchpointType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_touchpoint_type: Option<String>,
    /// Follower count for this box.
    #[serde(rename = "followerCount")]
    #[serde(default)]
    pub follower_count: i64,
    /// Comment count for this box.
    #[serde(rename = "commentCount")]
    #[serde(default)]
    pub comment_count: i64,
    /// Gmail thread count for this box.
    #[serde(rename = "gmailThreadCount")]
    #[serde(default)]
    pub gmail_thread_count: i64,
    /// File count for this box.
    #[serde(rename = "fileCount")]
    #[serde(default)]
    pub file_count: i64,
    /// Custom field values indexed by field key; each value follows its pipeline field type. Null values are omitted.
    #[serde(default)]
    pub fields: HashMap<String, BoxFieldValue>,
    /// AI autofill progress indexed by field key.
    #[serde(rename = "fieldsAutofillStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields_autofill_status: Option<HashMap<String, Option<BoxAutofillStatus>>>,
    /// Stage history entries for this box.
    #[serde(rename = "stageHistoryEntries")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_history_entries: Option<Vec<BoxStageHistoryEntry>>,
    /// Unique key identifying this box.
    #[serde(default)]
    pub key: String,
    /// Age score calculated as 1 / (0.3 times days since last activity + 1).
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub freshness: f64,
    /// Validation failures associated with the box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub violations: Option<Vec<BoxViolation>>,
}

impl Box_ {
    pub fn builder() -> Box_Builder {
        <Box_Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Box_Builder {
    last_saved_timestamp: Option<i64>,
    pipeline_key: Option<String>,
    creator_key: Option<String>,
    creation_timestamp: Option<i64>,
    last_updated_timestamp: Option<i64>,
    last_email_updated_timestamp: Option<i64>,
    last_stage_change_timestamp: Option<i64>,
    last_comment_timestamp: Option<i64>,
    last_email_from: Option<String>,
    first_email_from: Option<String>,
    total_number_of_emails: Option<i64>,
    total_number_of_sent_emails: Option<i64>,
    total_number_of_last_sent_email_views: Option<i64>,
    total_number_of_last_sent_email_links_clicks: Option<i64>,
    total_number_of_sent_emails_views: Option<i64>,
    total_number_of_received_emails: Option<i64>,
    first_email_timestamp: Option<i64>,
    first_email_sent_timestamp: Option<i64>,
    first_email_received_timestamp: Option<i64>,
    last_email_sent_timestamp: Option<i64>,
    last_email_received_timestamp: Option<i64>,
    name: Option<String>,
    notes: Option<String>,
    summary_snippet: Option<String>,
    assigned_to: Option<Vec<UserBrief>>,
    creator_sharing_entry: Option<UserBrief>,
    follower_sharing_entries: Option<Vec<UserBrief>>,
    stage_key: Option<String>,
    follower_keys: Option<Vec<String>>,
    linked_box_keys: Option<Vec<String>>,
    contacts: Option<Vec<BoxContactsItem>>,
    organizations: Option<Vec<BoxOrganizationsItem>>,
    email_addresses_auto_extracted: Option<Vec<String>>,
    email_addresses_blacklist: Option<Vec<String>>,
    email_addresses: Option<Vec<String>>,
    task_complete_count: Option<i64>,
    task_incomplete_count: Option<i64>,
    task_overdue_count: Option<i64>,
    task_assignee_key_set: Option<Vec<String>>,
    soonest_task_due_date: Option<i64>,
    earliest_overdue_task_due_date: Option<i64>,
    overdue_task_assignee_key_set: Option<Vec<String>>,
    incomplete_task_assignee_key_set: Option<Vec<String>>,
    task_assignee_sharing_entry_set: Option<Vec<UserBrief>>,
    overdue_task_assignee_sharing_entry_set: Option<Vec<UserBrief>>,
    incomplete_task_assignee_sharing_entry_set: Option<Vec<UserBrief>>,
    task_percentage_complete: Option<f64>,
    task_total: Option<i64>,
    creation_source_type: Option<String>,
    call_log_count: Option<i64>,
    meeting_notes_count: Option<i64>,
    most_recent_call_log_timestamp: Option<i64>,
    most_recent_meeting_notes_timestamp: Option<i64>,
    event_count: Option<i64>,
    first_event_timestamp: Option<i64>,
    last_event_timestamp: Option<i64>,
    next_event_timestamp: Option<i64>,
    most_recent_last_sent_email_views_timestamp: Option<i64>,
    most_recent_last_sent_email_link_clicked_timestamp: Option<i64>,
    most_recent_sent_emails_views_timestamp: Option<i64>,
    first_call_log_timestamp: Option<i64>,
    first_meeting_notes_timestamp: Option<i64>,
    total_call_log_duration: Option<i64>,
    total_meeting_notes_duration: Option<i64>,
    last_touchpoint_timestamp: Option<i64>,
    last_touchpoint_type: Option<String>,
    follower_count: Option<i64>,
    comment_count: Option<i64>,
    gmail_thread_count: Option<i64>,
    file_count: Option<i64>,
    fields: Option<HashMap<String, BoxFieldValue>>,
    fields_autofill_status: Option<HashMap<String, Option<BoxAutofillStatus>>>,
    stage_history_entries: Option<Vec<BoxStageHistoryEntry>>,
    key: Option<String>,
    freshness: Option<f64>,
    violations: Option<Vec<BoxViolation>>,
}

impl Box_Builder {
    pub fn last_saved_timestamp(mut self, value: i64) -> Self {
        self.last_saved_timestamp = Some(value);
        self
    }

    pub fn pipeline_key(mut self, value: impl Into<String>) -> Self {
        self.pipeline_key = Some(value.into());
        self
    }

    pub fn creator_key(mut self, value: impl Into<String>) -> Self {
        self.creator_key = Some(value.into());
        self
    }

    pub fn creation_timestamp(mut self, value: i64) -> Self {
        self.creation_timestamp = Some(value);
        self
    }

    pub fn last_updated_timestamp(mut self, value: i64) -> Self {
        self.last_updated_timestamp = Some(value);
        self
    }

    pub fn last_email_updated_timestamp(mut self, value: i64) -> Self {
        self.last_email_updated_timestamp = Some(value);
        self
    }

    pub fn last_stage_change_timestamp(mut self, value: i64) -> Self {
        self.last_stage_change_timestamp = Some(value);
        self
    }

    pub fn last_comment_timestamp(mut self, value: i64) -> Self {
        self.last_comment_timestamp = Some(value);
        self
    }

    pub fn last_email_from(mut self, value: impl Into<String>) -> Self {
        self.last_email_from = Some(value.into());
        self
    }

    pub fn first_email_from(mut self, value: impl Into<String>) -> Self {
        self.first_email_from = Some(value.into());
        self
    }

    pub fn total_number_of_emails(mut self, value: i64) -> Self {
        self.total_number_of_emails = Some(value);
        self
    }

    pub fn total_number_of_sent_emails(mut self, value: i64) -> Self {
        self.total_number_of_sent_emails = Some(value);
        self
    }

    pub fn total_number_of_last_sent_email_views(mut self, value: i64) -> Self {
        self.total_number_of_last_sent_email_views = Some(value);
        self
    }

    pub fn total_number_of_last_sent_email_links_clicks(mut self, value: i64) -> Self {
        self.total_number_of_last_sent_email_links_clicks = Some(value);
        self
    }

    pub fn total_number_of_sent_emails_views(mut self, value: i64) -> Self {
        self.total_number_of_sent_emails_views = Some(value);
        self
    }

    pub fn total_number_of_received_emails(mut self, value: i64) -> Self {
        self.total_number_of_received_emails = Some(value);
        self
    }

    pub fn first_email_timestamp(mut self, value: i64) -> Self {
        self.first_email_timestamp = Some(value);
        self
    }

    pub fn first_email_sent_timestamp(mut self, value: i64) -> Self {
        self.first_email_sent_timestamp = Some(value);
        self
    }

    pub fn first_email_received_timestamp(mut self, value: i64) -> Self {
        self.first_email_received_timestamp = Some(value);
        self
    }

    pub fn last_email_sent_timestamp(mut self, value: i64) -> Self {
        self.last_email_sent_timestamp = Some(value);
        self
    }

    pub fn last_email_received_timestamp(mut self, value: i64) -> Self {
        self.last_email_received_timestamp = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn summary_snippet(mut self, value: impl Into<String>) -> Self {
        self.summary_snippet = Some(value.into());
        self
    }

    pub fn assigned_to(mut self, value: Vec<UserBrief>) -> Self {
        self.assigned_to = Some(value);
        self
    }

    pub fn creator_sharing_entry(mut self, value: UserBrief) -> Self {
        self.creator_sharing_entry = Some(value);
        self
    }

    pub fn follower_sharing_entries(mut self, value: Vec<UserBrief>) -> Self {
        self.follower_sharing_entries = Some(value);
        self
    }

    pub fn stage_key(mut self, value: impl Into<String>) -> Self {
        self.stage_key = Some(value.into());
        self
    }

    pub fn follower_keys(mut self, value: Vec<String>) -> Self {
        self.follower_keys = Some(value);
        self
    }

    pub fn linked_box_keys(mut self, value: Vec<String>) -> Self {
        self.linked_box_keys = Some(value);
        self
    }

    pub fn contacts(mut self, value: Vec<BoxContactsItem>) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn organizations(mut self, value: Vec<BoxOrganizationsItem>) -> Self {
        self.organizations = Some(value);
        self
    }

    pub fn email_addresses_auto_extracted(mut self, value: Vec<String>) -> Self {
        self.email_addresses_auto_extracted = Some(value);
        self
    }

    pub fn email_addresses_blacklist(mut self, value: Vec<String>) -> Self {
        self.email_addresses_blacklist = Some(value);
        self
    }

    pub fn email_addresses(mut self, value: Vec<String>) -> Self {
        self.email_addresses = Some(value);
        self
    }

    pub fn task_complete_count(mut self, value: i64) -> Self {
        self.task_complete_count = Some(value);
        self
    }

    pub fn task_incomplete_count(mut self, value: i64) -> Self {
        self.task_incomplete_count = Some(value);
        self
    }

    pub fn task_overdue_count(mut self, value: i64) -> Self {
        self.task_overdue_count = Some(value);
        self
    }

    pub fn task_assignee_key_set(mut self, value: Vec<String>) -> Self {
        self.task_assignee_key_set = Some(value);
        self
    }

    pub fn soonest_task_due_date(mut self, value: i64) -> Self {
        self.soonest_task_due_date = Some(value);
        self
    }

    pub fn earliest_overdue_task_due_date(mut self, value: i64) -> Self {
        self.earliest_overdue_task_due_date = Some(value);
        self
    }

    pub fn overdue_task_assignee_key_set(mut self, value: Vec<String>) -> Self {
        self.overdue_task_assignee_key_set = Some(value);
        self
    }

    pub fn incomplete_task_assignee_key_set(mut self, value: Vec<String>) -> Self {
        self.incomplete_task_assignee_key_set = Some(value);
        self
    }

    pub fn task_assignee_sharing_entry_set(mut self, value: Vec<UserBrief>) -> Self {
        self.task_assignee_sharing_entry_set = Some(value);
        self
    }

    pub fn overdue_task_assignee_sharing_entry_set(mut self, value: Vec<UserBrief>) -> Self {
        self.overdue_task_assignee_sharing_entry_set = Some(value);
        self
    }

    pub fn incomplete_task_assignee_sharing_entry_set(mut self, value: Vec<UserBrief>) -> Self {
        self.incomplete_task_assignee_sharing_entry_set = Some(value);
        self
    }

    pub fn task_percentage_complete(mut self, value: f64) -> Self {
        self.task_percentage_complete = Some(value);
        self
    }

    pub fn task_total(mut self, value: i64) -> Self {
        self.task_total = Some(value);
        self
    }

    pub fn creation_source_type(mut self, value: impl Into<String>) -> Self {
        self.creation_source_type = Some(value.into());
        self
    }

    pub fn call_log_count(mut self, value: i64) -> Self {
        self.call_log_count = Some(value);
        self
    }

    pub fn meeting_notes_count(mut self, value: i64) -> Self {
        self.meeting_notes_count = Some(value);
        self
    }

    pub fn most_recent_call_log_timestamp(mut self, value: i64) -> Self {
        self.most_recent_call_log_timestamp = Some(value);
        self
    }

    pub fn most_recent_meeting_notes_timestamp(mut self, value: i64) -> Self {
        self.most_recent_meeting_notes_timestamp = Some(value);
        self
    }

    pub fn event_count(mut self, value: i64) -> Self {
        self.event_count = Some(value);
        self
    }

    pub fn first_event_timestamp(mut self, value: i64) -> Self {
        self.first_event_timestamp = Some(value);
        self
    }

    pub fn last_event_timestamp(mut self, value: i64) -> Self {
        self.last_event_timestamp = Some(value);
        self
    }

    pub fn next_event_timestamp(mut self, value: i64) -> Self {
        self.next_event_timestamp = Some(value);
        self
    }

    pub fn most_recent_last_sent_email_views_timestamp(mut self, value: i64) -> Self {
        self.most_recent_last_sent_email_views_timestamp = Some(value);
        self
    }

    pub fn most_recent_last_sent_email_link_clicked_timestamp(mut self, value: i64) -> Self {
        self.most_recent_last_sent_email_link_clicked_timestamp = Some(value);
        self
    }

    pub fn most_recent_sent_emails_views_timestamp(mut self, value: i64) -> Self {
        self.most_recent_sent_emails_views_timestamp = Some(value);
        self
    }

    pub fn first_call_log_timestamp(mut self, value: i64) -> Self {
        self.first_call_log_timestamp = Some(value);
        self
    }

    pub fn first_meeting_notes_timestamp(mut self, value: i64) -> Self {
        self.first_meeting_notes_timestamp = Some(value);
        self
    }

    pub fn total_call_log_duration(mut self, value: i64) -> Self {
        self.total_call_log_duration = Some(value);
        self
    }

    pub fn total_meeting_notes_duration(mut self, value: i64) -> Self {
        self.total_meeting_notes_duration = Some(value);
        self
    }

    pub fn last_touchpoint_timestamp(mut self, value: i64) -> Self {
        self.last_touchpoint_timestamp = Some(value);
        self
    }

    pub fn last_touchpoint_type(mut self, value: impl Into<String>) -> Self {
        self.last_touchpoint_type = Some(value.into());
        self
    }

    pub fn follower_count(mut self, value: i64) -> Self {
        self.follower_count = Some(value);
        self
    }

    pub fn comment_count(mut self, value: i64) -> Self {
        self.comment_count = Some(value);
        self
    }

    pub fn gmail_thread_count(mut self, value: i64) -> Self {
        self.gmail_thread_count = Some(value);
        self
    }

    pub fn file_count(mut self, value: i64) -> Self {
        self.file_count = Some(value);
        self
    }

    pub fn fields(mut self, value: HashMap<String, BoxFieldValue>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn fields_autofill_status(mut self, value: HashMap<String, Option<BoxAutofillStatus>>) -> Self {
        self.fields_autofill_status = Some(value);
        self
    }

    pub fn stage_history_entries(mut self, value: Vec<BoxStageHistoryEntry>) -> Self {
        self.stage_history_entries = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn freshness(mut self, value: f64) -> Self {
        self.freshness = Some(value);
        self
    }

    pub fn violations(mut self, value: Vec<BoxViolation>) -> Self {
        self.violations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Box_`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total_number_of_emails`](Box_Builder::total_number_of_emails)
    /// - [`total_number_of_sent_emails`](Box_Builder::total_number_of_sent_emails)
    /// - [`total_number_of_last_sent_email_views`](Box_Builder::total_number_of_last_sent_email_views)
    /// - [`total_number_of_last_sent_email_links_clicks`](Box_Builder::total_number_of_last_sent_email_links_clicks)
    /// - [`total_number_of_sent_emails_views`](Box_Builder::total_number_of_sent_emails_views)
    /// - [`total_number_of_received_emails`](Box_Builder::total_number_of_received_emails)
    /// - [`assigned_to`](Box_Builder::assigned_to)
    /// - [`follower_sharing_entries`](Box_Builder::follower_sharing_entries)
    /// - [`email_addresses`](Box_Builder::email_addresses)
    /// - [`task_complete_count`](Box_Builder::task_complete_count)
    /// - [`task_incomplete_count`](Box_Builder::task_incomplete_count)
    /// - [`task_overdue_count`](Box_Builder::task_overdue_count)
    /// - [`task_assignee_sharing_entry_set`](Box_Builder::task_assignee_sharing_entry_set)
    /// - [`overdue_task_assignee_sharing_entry_set`](Box_Builder::overdue_task_assignee_sharing_entry_set)
    /// - [`incomplete_task_assignee_sharing_entry_set`](Box_Builder::incomplete_task_assignee_sharing_entry_set)
    /// - [`task_percentage_complete`](Box_Builder::task_percentage_complete)
    /// - [`task_total`](Box_Builder::task_total)
    /// - [`call_log_count`](Box_Builder::call_log_count)
    /// - [`meeting_notes_count`](Box_Builder::meeting_notes_count)
    /// - [`event_count`](Box_Builder::event_count)
    /// - [`total_call_log_duration`](Box_Builder::total_call_log_duration)
    /// - [`total_meeting_notes_duration`](Box_Builder::total_meeting_notes_duration)
    /// - [`follower_count`](Box_Builder::follower_count)
    /// - [`comment_count`](Box_Builder::comment_count)
    /// - [`gmail_thread_count`](Box_Builder::gmail_thread_count)
    /// - [`file_count`](Box_Builder::file_count)
    /// - [`fields`](Box_Builder::fields)
    /// - [`key`](Box_Builder::key)
    /// - [`freshness`](Box_Builder::freshness)
    pub fn build(self) -> Result<Box_, BuildError> {
        Ok(Box_ {
            last_saved_timestamp: self.last_saved_timestamp,
            pipeline_key: self.pipeline_key,
            creator_key: self.creator_key,
            creation_timestamp: self.creation_timestamp,
            last_updated_timestamp: self.last_updated_timestamp,
            last_email_updated_timestamp: self.last_email_updated_timestamp,
            last_stage_change_timestamp: self.last_stage_change_timestamp,
            last_comment_timestamp: self.last_comment_timestamp,
            last_email_from: self.last_email_from,
            first_email_from: self.first_email_from,
            total_number_of_emails: self.total_number_of_emails.ok_or_else(|| BuildError::missing_field("total_number_of_emails"))?,
            total_number_of_sent_emails: self.total_number_of_sent_emails.ok_or_else(|| BuildError::missing_field("total_number_of_sent_emails"))?,
            total_number_of_last_sent_email_views: self.total_number_of_last_sent_email_views.ok_or_else(|| BuildError::missing_field("total_number_of_last_sent_email_views"))?,
            total_number_of_last_sent_email_links_clicks: self.total_number_of_last_sent_email_links_clicks.ok_or_else(|| BuildError::missing_field("total_number_of_last_sent_email_links_clicks"))?,
            total_number_of_sent_emails_views: self.total_number_of_sent_emails_views.ok_or_else(|| BuildError::missing_field("total_number_of_sent_emails_views"))?,
            total_number_of_received_emails: self.total_number_of_received_emails.ok_or_else(|| BuildError::missing_field("total_number_of_received_emails"))?,
            first_email_timestamp: self.first_email_timestamp,
            first_email_sent_timestamp: self.first_email_sent_timestamp,
            first_email_received_timestamp: self.first_email_received_timestamp,
            last_email_sent_timestamp: self.last_email_sent_timestamp,
            last_email_received_timestamp: self.last_email_received_timestamp,
            name: self.name,
            notes: self.notes,
            summary_snippet: self.summary_snippet,
            assigned_to: self.assigned_to.ok_or_else(|| BuildError::missing_field("assigned_to"))?,
            creator_sharing_entry: self.creator_sharing_entry,
            follower_sharing_entries: self.follower_sharing_entries.ok_or_else(|| BuildError::missing_field("follower_sharing_entries"))?,
            stage_key: self.stage_key,
            follower_keys: self.follower_keys,
            linked_box_keys: self.linked_box_keys,
            contacts: self.contacts,
            organizations: self.organizations,
            email_addresses_auto_extracted: self.email_addresses_auto_extracted,
            email_addresses_blacklist: self.email_addresses_blacklist,
            email_addresses: self.email_addresses.ok_or_else(|| BuildError::missing_field("email_addresses"))?,
            task_complete_count: self.task_complete_count.ok_or_else(|| BuildError::missing_field("task_complete_count"))?,
            task_incomplete_count: self.task_incomplete_count.ok_or_else(|| BuildError::missing_field("task_incomplete_count"))?,
            task_overdue_count: self.task_overdue_count.ok_or_else(|| BuildError::missing_field("task_overdue_count"))?,
            task_assignee_key_set: self.task_assignee_key_set,
            soonest_task_due_date: self.soonest_task_due_date,
            earliest_overdue_task_due_date: self.earliest_overdue_task_due_date,
            overdue_task_assignee_key_set: self.overdue_task_assignee_key_set,
            incomplete_task_assignee_key_set: self.incomplete_task_assignee_key_set,
            task_assignee_sharing_entry_set: self.task_assignee_sharing_entry_set.ok_or_else(|| BuildError::missing_field("task_assignee_sharing_entry_set"))?,
            overdue_task_assignee_sharing_entry_set: self.overdue_task_assignee_sharing_entry_set.ok_or_else(|| BuildError::missing_field("overdue_task_assignee_sharing_entry_set"))?,
            incomplete_task_assignee_sharing_entry_set: self.incomplete_task_assignee_sharing_entry_set.ok_or_else(|| BuildError::missing_field("incomplete_task_assignee_sharing_entry_set"))?,
            task_percentage_complete: self.task_percentage_complete.ok_or_else(|| BuildError::missing_field("task_percentage_complete"))?,
            task_total: self.task_total.ok_or_else(|| BuildError::missing_field("task_total"))?,
            creation_source_type: self.creation_source_type,
            call_log_count: self.call_log_count.ok_or_else(|| BuildError::missing_field("call_log_count"))?,
            meeting_notes_count: self.meeting_notes_count.ok_or_else(|| BuildError::missing_field("meeting_notes_count"))?,
            most_recent_call_log_timestamp: self.most_recent_call_log_timestamp,
            most_recent_meeting_notes_timestamp: self.most_recent_meeting_notes_timestamp,
            event_count: self.event_count.ok_or_else(|| BuildError::missing_field("event_count"))?,
            first_event_timestamp: self.first_event_timestamp,
            last_event_timestamp: self.last_event_timestamp,
            next_event_timestamp: self.next_event_timestamp,
            most_recent_last_sent_email_views_timestamp: self.most_recent_last_sent_email_views_timestamp,
            most_recent_last_sent_email_link_clicked_timestamp: self.most_recent_last_sent_email_link_clicked_timestamp,
            most_recent_sent_emails_views_timestamp: self.most_recent_sent_emails_views_timestamp,
            first_call_log_timestamp: self.first_call_log_timestamp,
            first_meeting_notes_timestamp: self.first_meeting_notes_timestamp,
            total_call_log_duration: self.total_call_log_duration.ok_or_else(|| BuildError::missing_field("total_call_log_duration"))?,
            total_meeting_notes_duration: self.total_meeting_notes_duration.ok_or_else(|| BuildError::missing_field("total_meeting_notes_duration"))?,
            last_touchpoint_timestamp: self.last_touchpoint_timestamp,
            last_touchpoint_type: self.last_touchpoint_type,
            follower_count: self.follower_count.ok_or_else(|| BuildError::missing_field("follower_count"))?,
            comment_count: self.comment_count.ok_or_else(|| BuildError::missing_field("comment_count"))?,
            gmail_thread_count: self.gmail_thread_count.ok_or_else(|| BuildError::missing_field("gmail_thread_count"))?,
            file_count: self.file_count.ok_or_else(|| BuildError::missing_field("file_count"))?,
            fields: self.fields.ok_or_else(|| BuildError::missing_field("fields"))?,
            fields_autofill_status: self.fields_autofill_status,
            stage_history_entries: self.stage_history_entries,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            freshness: self.freshness.ok_or_else(|| BuildError::missing_field("freshness"))?,
            violations: self.violations,
        })
    }
}
