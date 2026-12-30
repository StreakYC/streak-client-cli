pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentSessionTranscriptEntry {
        #[serde(rename = "reasoning")]
        #[non_exhaustive]
        Reasoning {
            #[serde(default)]
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
            #[serde(default)]
            text: String,
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
        },

        #[serde(rename = "agent_message")]
        #[non_exhaustive]
        AgentMessage {
            #[serde(default)]
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
            #[serde(default)]
            text: String,
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
        },

        #[serde(rename = "tool_call")]
        #[non_exhaustive]
        ToolCall {
            #[serde(default)]
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
            #[serde(default)]
            name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            input: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            output: Option<String>,
            status: ToolCallStatus,
            #[serde(rename = "exitCode")]
            #[serde(skip_serializing_if = "Option::is_none")]
            exit_code: Option<i64>,
            #[serde(rename = "durationMs")]
            #[serde(skip_serializing_if = "Option::is_none")]
            duration_ms: Option<i64>,
            id: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<i64>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl AgentSessionTranscriptEntry {
    pub fn reasoning(id: String, text: String, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::Reasoning { id, timestamp: None, text, id, timestamp }
    }

    pub fn agent_message(id: String, text: String, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::AgentMessage { id, timestamp: None, text, id, timestamp }
    }

    pub fn tool_call(id: String, name: String, status: ToolCallStatus, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp: None, name, input: None, output: None, status, exit_code: None, duration_ms: None, id, timestamp }
    }

    pub fn reasoning_with_timestamp(id: String, timestamp: i64, text: String, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::Reasoning { id, timestamp: Some(timestamp), text, id, timestamp }
    }

    pub fn agent_message_with_timestamp(id: String, timestamp: i64, text: String, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::AgentMessage { id, timestamp: Some(timestamp), text, id, timestamp }
    }

    pub fn tool_call_with_timestamp(id: String, timestamp: i64, name: String, input: Option<String>, output: Option<String>, status: ToolCallStatus, exit_code: Option<i64>, duration_ms: Option<i64>, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp: Some(timestamp), name, input, output, status, exit_code, duration_ms, id, timestamp }
    }

    pub fn tool_call_with_input(id: String, timestamp: Option<i64>, name: String, input: String, output: Option<String>, status: ToolCallStatus, exit_code: Option<i64>, duration_ms: Option<i64>, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp, name, input: Some(input), output, status, exit_code, duration_ms, id, timestamp }
    }

    pub fn tool_call_with_output(id: String, timestamp: Option<i64>, name: String, input: Option<String>, output: String, status: ToolCallStatus, exit_code: Option<i64>, duration_ms: Option<i64>, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp, name, input, output: Some(output), status, exit_code, duration_ms, id, timestamp }
    }

    pub fn tool_call_with_exit_code(id: String, timestamp: Option<i64>, name: String, input: Option<String>, output: Option<String>, status: ToolCallStatus, exit_code: i64, duration_ms: Option<i64>, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp, name, input, output, status, exit_code: Some(exit_code), duration_ms, id, timestamp }
    }

    pub fn tool_call_with_duration_ms(id: String, timestamp: Option<i64>, name: String, input: Option<String>, output: Option<String>, status: ToolCallStatus, exit_code: Option<i64>, duration_ms: i64, id: String, timestamp: Option<Option<i64>>) -> Self {
        Self::ToolCall { id, timestamp, name, input, output, status, exit_code, duration_ms: Some(duration_ms), id, timestamp }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }

    pub fn get_id(&self) -> &str {
        match self {
                    Self::Reasoning { id, .. } => id,
                    Self::AgentMessage { id, .. } => id,
                    Self::ToolCall { id, .. } => id,
                    Self::__Unknown(_) => panic!("get_id() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }

    pub fn get_timestamp(&self) -> &Option<i64> {
        match self {
                    Self::Reasoning { timestamp, .. } => timestamp,
                    Self::AgentMessage { timestamp, .. } => timestamp,
                    Self::ToolCall { timestamp, .. } => timestamp,
                    Self::__Unknown(_) => panic!("get_timestamp() called on __Unknown variant; inspect the raw JSON value directly"),
                }
    }
}
