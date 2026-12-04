pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A box and its recent teammate viewers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TrendingBox {
    /// The viewed box.
    #[serde(default)]
    pub r#box: Box_,
    /// Number of distinct teammates who viewed this box in the last seven days, excluding the current user.
    #[serde(rename = "viewerCount")]
    #[serde(default)]
    pub viewer_count: i64,
    /// Available viewer profiles, ordered by their most recent visit.
    #[serde(default)]
    pub viewers: Vec<UserBrief>,
}

impl TrendingBox {
    pub fn builder() -> TrendingBoxBuilder {
        <TrendingBoxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TrendingBoxBuilder {
    r#box: Option<Box_>,
    viewer_count: Option<i64>,
    viewers: Option<Vec<UserBrief>>,
}

impl TrendingBoxBuilder {
    pub fn r#box(mut self, value: Box_) -> Self {
        self.r#box = Some(value);
        self
    }

    pub fn viewer_count(mut self, value: i64) -> Self {
        self.viewer_count = Some(value);
        self
    }

    pub fn viewers(mut self, value: Vec<UserBrief>) -> Self {
        self.viewers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TrendingBox`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#box`](TrendingBoxBuilder::r#box)
    /// - [`viewer_count`](TrendingBoxBuilder::viewer_count)
    /// - [`viewers`](TrendingBoxBuilder::viewers)
    pub fn build(self) -> Result<TrendingBox, BuildError> {
        Ok(TrendingBox {
            r#box: self.r#box.ok_or_else(|| BuildError::missing_field("r#box"))?,
            viewer_count: self.viewer_count.ok_or_else(|| BuildError::missing_field("viewer_count"))?,
            viewers: self.viewers.ok_or_else(|| BuildError::missing_field("viewers"))?,
        })
    }
}
