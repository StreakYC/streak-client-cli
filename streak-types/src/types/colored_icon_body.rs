pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A complete avatar icon. All three fields are required.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColoredIconBody {
    /// Material Symbols icon name.
    pub icon: ColoredIconBodyIcon,
    /// Icon color as a hex CSS color.
    #[serde(rename = "foregroundColor")]
    #[serde(default)]
    pub foreground_color: String,
    /// Background color as a hex CSS color.
    #[serde(rename = "backgroundColor")]
    #[serde(default)]
    pub background_color: String,
}

impl ColoredIconBody {
    pub fn builder() -> ColoredIconBodyBuilder {
        <ColoredIconBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ColoredIconBodyBuilder {
    icon: Option<ColoredIconBodyIcon>,
    foreground_color: Option<String>,
    background_color: Option<String>,
}

impl ColoredIconBodyBuilder {
    pub fn icon(mut self, value: ColoredIconBodyIcon) -> Self {
        self.icon = Some(value);
        self
    }

    pub fn foreground_color(mut self, value: impl Into<String>) -> Self {
        self.foreground_color = Some(value.into());
        self
    }

    pub fn background_color(mut self, value: impl Into<String>) -> Self {
        self.background_color = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ColoredIconBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`icon`](ColoredIconBodyBuilder::icon)
    /// - [`foreground_color`](ColoredIconBodyBuilder::foreground_color)
    /// - [`background_color`](ColoredIconBodyBuilder::background_color)
    pub fn build(self) -> Result<ColoredIconBody, BuildError> {
        Ok(ColoredIconBody {
            icon: self.icon.ok_or_else(|| BuildError::missing_field("icon"))?,
            foreground_color: self.foreground_color.ok_or_else(|| BuildError::missing_field("foreground_color"))?,
            background_color: self.background_color.ok_or_else(|| BuildError::missing_field("background_color"))?,
        })
    }
}
