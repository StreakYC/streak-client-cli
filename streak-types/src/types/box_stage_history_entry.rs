pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Time a box has spent in a pipeline stage.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BoxStageHistoryEntry {
    /// Key of the pipeline stage.
    #[serde(rename = "stageKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_key: Option<String>,
    /// Most recent time the box entered the stage, in epoch milliseconds.
    #[serde(rename = "lastEntryToStageTs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_entry_to_stage_ts: Option<i64>,
    /// Accumulated time in this stage, in milliseconds.
    #[serde(rename = "timeInStageMs")]
    #[serde(default)]
    pub time_in_stage_ms: i64,
}

impl BoxStageHistoryEntry {
    pub fn builder() -> BoxStageHistoryEntryBuilder {
        <BoxStageHistoryEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BoxStageHistoryEntryBuilder {
    stage_key: Option<String>,
    last_entry_to_stage_ts: Option<i64>,
    time_in_stage_ms: Option<i64>,
}

impl BoxStageHistoryEntryBuilder {
    pub fn stage_key(mut self, value: impl Into<String>) -> Self {
        self.stage_key = Some(value.into());
        self
    }

    pub fn last_entry_to_stage_ts(mut self, value: i64) -> Self {
        self.last_entry_to_stage_ts = Some(value);
        self
    }

    pub fn time_in_stage_ms(mut self, value: i64) -> Self {
        self.time_in_stage_ms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BoxStageHistoryEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_in_stage_ms`](BoxStageHistoryEntryBuilder::time_in_stage_ms)
    pub fn build(self) -> Result<BoxStageHistoryEntry, BuildError> {
        Ok(BoxStageHistoryEntry {
            stage_key: self.stage_key,
            last_entry_to_stage_ts: self.last_entry_to_stage_ts,
            time_in_stage_ms: self.time_in_stage_ms.ok_or_else(|| BuildError::missing_field("time_in_stage_ms"))?,
        })
    }
}
