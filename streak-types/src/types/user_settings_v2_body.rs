pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserSettingsV2Body {
    /// Show the Add To Box button on Gmail thread rows.
    #[serde(rename = "streakIt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub streak_it: Option<bool>,
    /// Information shown in the box indicator on Gmail thread rows.
    #[serde(rename = "listIndicatorType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_indicator_type: Option<Vec<ListIndicator>>,
    /// Turn on email tracking by default for new emails.
    #[serde(rename = "pixelTrackingDefaultOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pixel_tracking_default_on: Option<bool>,
    /// Autocomplete snippets in compose.
    #[serde(rename = "snippetAutoComplete")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet_auto_complete: Option<bool>,
    /// Notify when a pipeline is shared with the user.
    #[serde(rename = "pipelineShared")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline_shared: Option<Vec<NotificationChannel>>,
    /// Notify about changes to boxes the user follows or is assigned to. When false, all followedBox* notifications are off.
    #[serde(rename = "followedBox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_box: Option<bool>,
    /// Notify when a followed box changes stage. Ignored while followedBox is false.
    #[serde(rename = "followedBoxStageChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_box_stage_change: Option<Vec<NotificationChannel>>,
    /// Notify about new comments on followed boxes. Ignored while followedBox is false.
    #[serde(rename = "followedBoxNewComment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_box_new_comment: Option<Vec<NotificationChannel>>,
    /// Notify when a box or task is assigned to the user. Ignored while followedBox is false.
    #[serde(rename = "followedAssignedToMe")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_assigned_to_me: Option<Vec<NotificationChannel>>,
    /// Notify when the user assigns a box or task to themselves. Ignored while followedBox is false.
    #[serde(rename = "followedAssignedToSelf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_assigned_to_self: Option<Vec<NotificationChannel>>,
    /// Notify about data changes on followed boxes. Ignored while followedBox is false.
    #[serde(rename = "followedBoxDataChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_box_data_change: Option<Vec<NotificationChannel>>,
    /// Notify about changes to all other boxes the user can access. When false, all anyBox* notifications are off.
    #[serde(rename = "anyBox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub any_box: Option<bool>,
    /// Notify when any box changes stage. Ignored while anyBox is false.
    #[serde(rename = "anyBoxStageChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub any_box_stage_change: Option<Vec<NotificationChannel>>,
    /// Notify about new comments on any box. Ignored while anyBox is false.
    #[serde(rename = "anyBoxNewComment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub any_box_new_comment: Option<Vec<NotificationChannel>>,
    /// Notify about data changes on any box. Ignored while anyBox is false.
    #[serde(rename = "anyBoxDataChange")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub any_box_data_change: Option<Vec<NotificationChannel>>,
    /// Notify when a new box is created.
    #[serde(rename = "newBox")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_box: Option<Vec<NotificationChannel>>,
    /// Notify when tasks are due.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<NotificationChannel>>,
    /// Notify when others complete tasks the user created.
    #[serde(rename = "tasksCompleted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks_completed: Option<Vec<NotificationChannel>>,
    /// Notify about new call logs and meeting notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meetings: Option<Vec<NotificationChannel>>,
    /// Notify when a pipeline import completes.
    #[serde(rename = "importJobStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_job_status: Option<Vec<NotificationChannel>>,
    /// Notify the first time a tracked email is read.
    #[serde(rename = "firstTrackedThreadRead")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_tracked_thread_read: Option<Vec<NotificationChannel>>,
    /// Notify the first time a tracked email is clicked.
    #[serde(rename = "firstTrackedThreadClick")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_tracked_thread_click: Option<Vec<NotificationChannel>>,
}

impl UserSettingsV2Body {
    pub fn builder() -> UserSettingsV2BodyBuilder {
        <UserSettingsV2BodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserSettingsV2BodyBuilder {
    streak_it: Option<bool>,
    list_indicator_type: Option<Vec<ListIndicator>>,
    pixel_tracking_default_on: Option<bool>,
    snippet_auto_complete: Option<bool>,
    pipeline_shared: Option<Vec<NotificationChannel>>,
    followed_box: Option<bool>,
    followed_box_stage_change: Option<Vec<NotificationChannel>>,
    followed_box_new_comment: Option<Vec<NotificationChannel>>,
    followed_assigned_to_me: Option<Vec<NotificationChannel>>,
    followed_assigned_to_self: Option<Vec<NotificationChannel>>,
    followed_box_data_change: Option<Vec<NotificationChannel>>,
    any_box: Option<bool>,
    any_box_stage_change: Option<Vec<NotificationChannel>>,
    any_box_new_comment: Option<Vec<NotificationChannel>>,
    any_box_data_change: Option<Vec<NotificationChannel>>,
    new_box: Option<Vec<NotificationChannel>>,
    tasks: Option<Vec<NotificationChannel>>,
    tasks_completed: Option<Vec<NotificationChannel>>,
    meetings: Option<Vec<NotificationChannel>>,
    import_job_status: Option<Vec<NotificationChannel>>,
    first_tracked_thread_read: Option<Vec<NotificationChannel>>,
    first_tracked_thread_click: Option<Vec<NotificationChannel>>,
}

impl UserSettingsV2BodyBuilder {
    pub fn streak_it(mut self, value: bool) -> Self {
        self.streak_it = Some(value);
        self
    }

    pub fn list_indicator_type(mut self, value: Vec<ListIndicator>) -> Self {
        self.list_indicator_type = Some(value);
        self
    }

    pub fn pixel_tracking_default_on(mut self, value: bool) -> Self {
        self.pixel_tracking_default_on = Some(value);
        self
    }

    pub fn snippet_auto_complete(mut self, value: bool) -> Self {
        self.snippet_auto_complete = Some(value);
        self
    }

    pub fn pipeline_shared(mut self, value: Vec<NotificationChannel>) -> Self {
        self.pipeline_shared = Some(value);
        self
    }

    pub fn followed_box(mut self, value: bool) -> Self {
        self.followed_box = Some(value);
        self
    }

    pub fn followed_box_stage_change(mut self, value: Vec<NotificationChannel>) -> Self {
        self.followed_box_stage_change = Some(value);
        self
    }

    pub fn followed_box_new_comment(mut self, value: Vec<NotificationChannel>) -> Self {
        self.followed_box_new_comment = Some(value);
        self
    }

    pub fn followed_assigned_to_me(mut self, value: Vec<NotificationChannel>) -> Self {
        self.followed_assigned_to_me = Some(value);
        self
    }

    pub fn followed_assigned_to_self(mut self, value: Vec<NotificationChannel>) -> Self {
        self.followed_assigned_to_self = Some(value);
        self
    }

    pub fn followed_box_data_change(mut self, value: Vec<NotificationChannel>) -> Self {
        self.followed_box_data_change = Some(value);
        self
    }

    pub fn any_box(mut self, value: bool) -> Self {
        self.any_box = Some(value);
        self
    }

    pub fn any_box_stage_change(mut self, value: Vec<NotificationChannel>) -> Self {
        self.any_box_stage_change = Some(value);
        self
    }

    pub fn any_box_new_comment(mut self, value: Vec<NotificationChannel>) -> Self {
        self.any_box_new_comment = Some(value);
        self
    }

    pub fn any_box_data_change(mut self, value: Vec<NotificationChannel>) -> Self {
        self.any_box_data_change = Some(value);
        self
    }

    pub fn new_box(mut self, value: Vec<NotificationChannel>) -> Self {
        self.new_box = Some(value);
        self
    }

    pub fn tasks(mut self, value: Vec<NotificationChannel>) -> Self {
        self.tasks = Some(value);
        self
    }

    pub fn tasks_completed(mut self, value: Vec<NotificationChannel>) -> Self {
        self.tasks_completed = Some(value);
        self
    }

    pub fn meetings(mut self, value: Vec<NotificationChannel>) -> Self {
        self.meetings = Some(value);
        self
    }

    pub fn import_job_status(mut self, value: Vec<NotificationChannel>) -> Self {
        self.import_job_status = Some(value);
        self
    }

    pub fn first_tracked_thread_read(mut self, value: Vec<NotificationChannel>) -> Self {
        self.first_tracked_thread_read = Some(value);
        self
    }

    pub fn first_tracked_thread_click(mut self, value: Vec<NotificationChannel>) -> Self {
        self.first_tracked_thread_click = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserSettingsV2Body`].
    pub fn build(self) -> Result<UserSettingsV2Body, BuildError> {
        Ok(UserSettingsV2Body {
            streak_it: self.streak_it,
            list_indicator_type: self.list_indicator_type,
            pixel_tracking_default_on: self.pixel_tracking_default_on,
            snippet_auto_complete: self.snippet_auto_complete,
            pipeline_shared: self.pipeline_shared,
            followed_box: self.followed_box,
            followed_box_stage_change: self.followed_box_stage_change,
            followed_box_new_comment: self.followed_box_new_comment,
            followed_assigned_to_me: self.followed_assigned_to_me,
            followed_assigned_to_self: self.followed_assigned_to_self,
            followed_box_data_change: self.followed_box_data_change,
            any_box: self.any_box,
            any_box_stage_change: self.any_box_stage_change,
            any_box_new_comment: self.any_box_new_comment,
            any_box_data_change: self.any_box_data_change,
            new_box: self.new_box,
            tasks: self.tasks,
            tasks_completed: self.tasks_completed,
            meetings: self.meetings,
            import_job_status: self.import_job_status,
            first_tracked_thread_read: self.first_tracked_thread_read,
            first_tracked_thread_click: self.first_tracked_thread_click,
        })
    }
}

