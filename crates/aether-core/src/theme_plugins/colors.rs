//! 灵感配色只声明既有颜色角色，不允许夹带其他偏好。
use super::{Result, invalid, validate_seed};
use crate::settings::colors::COLOR_ROLES;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeColors {
    pub swatches: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exact: bool,
    pub light: BTreeMap<String, String>,
    pub dark: BTreeMap<String, String>,
}

impl ThemeColors {
    pub(super) fn validate(&self) -> Result<()> {
        if !(3..=5).contains(&self.swatches.len()) {
            return Err(invalid("Inspiration palette requires 3..=5 swatches"));
        }
        for swatch in &self.swatches {
            validate_seed(swatch)?;
        }
        for appearance in [&self.light, &self.dark] {
            if appearance.is_empty() {
                return Err(invalid("Inspiration appearance requires color roles"));
            }
            for (key, color) in appearance {
                if !COLOR_ROLES.contains(&key.as_str()) {
                    return Err(invalid(format!("Unknown theme color role: {key}")));
                }
                validate_seed(color)?;
            }
            if self.exact {
                if COLOR_ROLES.iter().any(|key| !appearance.contains_key(*key)) {
                    return Err(invalid("Exact palette requires every color role"));
                }
                if appearance.values().any(|color| {
                    !self
                        .swatches
                        .iter()
                        .any(|swatch| swatch.eq_ignore_ascii_case(color))
                        && !["#000000", "#FFFFFF"]
                            .iter()
                            .any(|neutral| neutral.eq_ignore_ascii_case(color))
                }) {
                    return Err(invalid(
                        "Exact palette colors must use its swatches or black and white",
                    ));
                }
                for key in ["colorAppBg", "colorPanelBg", "colorSearchBg"] {
                    if !appearance[key].eq_ignore_ascii_case(&self.swatches[0]) {
                        return Err(invalid("Exact palette surfaces must use the first swatch"));
                    }
                }
            }
        }
        Ok(())
    }
}
