pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum BoxTimelineEntry {
        #[serde(rename = "MEETING")]
        #[non_exhaustive]
        Meeting {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            obj: Meeting,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "CALENDAR_EVENT")]
        #[non_exhaustive]
        CalendarEvent {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: CalendarEventTimeline,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "COMMENT")]
        #[non_exhaustive]
        Comment {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: Comment,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "FILE")]
        #[non_exhaustive]
        File {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: File,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "THREAD")]
        #[non_exhaustive]
        Thread {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: UnifiedThreadSummary,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "HANGOUTS_CHAT")]
        #[non_exhaustive]
        HangoutsChat {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: HangoutsChatConversation,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "NEWSFEED_ENTRY")]
        #[non_exhaustive]
        NewsfeedEntry {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: NewsfeedEntry,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "AGENT_RUN")]
        #[non_exhaustive]
        AgentRun {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: AgentRunBrief,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "SHARED_DRAFT")]
        #[non_exhaustive]
        SharedDraft {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            obj: SharedDraft,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        #[serde(rename = "SHARED_CALENDAR_EVENT")]
        #[non_exhaustive]
        SharedCalendarEvent {
            #[serde(default)]
            key: String,
            #[serde(rename = "timelineDate")]
            #[serde(default)]
            timeline_date: i64,
            #[serde(default)]
            obj: SharedCalendarEvent,
            #[serde(default)]
            children: Vec<Box<BoxTimelineEntry>>,
            key: String,
            #[serde(rename = "timelineDate")]
            timeline_date: i64,
            children: Vec<Box<BoxTimelineEntry>>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl BoxTimelineEntry {
    pub fn meeting(key: String, timeline_date: i64, obj: Meeting, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::Meeting { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn calendar_event(key: String, timeline_date: i64, obj: CalendarEventTimeline, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::CalendarEvent { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn comment(key: String, timeline_date: i64, obj: Comment, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::Comment { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn file(key: String, timeline_date: i64, obj: File, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::File { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn thread(key: String, timeline_date: i64, obj: UnifiedThreadSummary, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::Thread { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn hangouts_chat(key: String, timeline_date: i64, obj: HangoutsChatConversation, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::HangoutsChat { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn newsfeed_entry(key: String, timeline_date: i64, obj: NewsfeedEntry, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::NewsfeedEntry { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn agent_run(key: String, timeline_date: i64, obj: AgentRunBrief, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::AgentRun { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn shared_draft(key: String, timeline_date: i64, obj: SharedDraft, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::SharedDraft { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn shared_calendar_event(key: String, timeline_date: i64, obj: SharedCalendarEvent, children: Vec<Box<BoxTimelineEntry>>, key: String, timeline_date: i64, children: Vec<BoxTimelineEntry>) -> Self {
        Self::SharedCalendarEvent { key, timeline_date, obj, children, key, timeline_date, children }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }

    pub fn get_key(&self) -> &str {
        match self {
                    Self::Meeting { key, .. } => key,
                    Self::CalendarEvent { key, .. } => key,
                    Self::Comment { key, .. } => key,
                    Self::File { key, .. } => key,
                    Self::Thread { key, .. } => key,
                    Self::HangoutsChat { key, .. } => key,
                    Self::NewsfeedEntry { key, .. } => key,
                    Self::AgentRun { key, .. } => key,
                    Self::SharedDraft { key, .. } => key,
                    Self::SharedCalendarEvent { key, .. } => key,
                    Self::__Unknown(_) => panic!("get_key() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }

    pub fn get_timeline_date(&self) -> &i64 {
        match self {
                    Self::Meeting { timeline_date, .. } => timeline_date,
                    Self::CalendarEvent { timeline_date, .. } => timeline_date,
                    Self::Comment { timeline_date, .. } => timeline_date,
                    Self::File { timeline_date, .. } => timeline_date,
                    Self::Thread { timeline_date, .. } => timeline_date,
                    Self::HangoutsChat { timeline_date, .. } => timeline_date,
                    Self::NewsfeedEntry { timeline_date, .. } => timeline_date,
                    Self::AgentRun { timeline_date, .. } => timeline_date,
                    Self::SharedDraft { timeline_date, .. } => timeline_date,
                    Self::SharedCalendarEvent { timeline_date, .. } => timeline_date,
                    Self::__Unknown(_) => panic!("get_timeline_date() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }

    pub fn get_children(&self) -> &Vec<BoxTimelineEntry> {
        match self {
                    Self::Meeting { children, .. } => children,
                    Self::CalendarEvent { children, .. } => children,
                    Self::Comment { children, .. } => children,
                    Self::File { children, .. } => children,
                    Self::Thread { children, .. } => children,
                    Self::HangoutsChat { children, .. } => children,
                    Self::NewsfeedEntry { children, .. } => children,
                    Self::AgentRun { children, .. } => children,
                    Self::SharedDraft { children, .. } => children,
                    Self::SharedCalendarEvent { children, .. } => children,
                    Self::__Unknown(_) => panic!("get_children() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }
}
