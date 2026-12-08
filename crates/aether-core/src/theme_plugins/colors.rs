//! 灵感配色只声明既有颜色角色，不允许夹带其他偏好。
use super::{Result, invalid, validate_seed};
use crate::settings::colors::COLOR_ROLES;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeColors {
    pub swatches: [String; 5],
    pub light: BTreeMap<String, String>,
    pub dark: BTreeMap<String, String>,
}

impl ThemeColors {
    pub(super) fn validate(&self) -> Result<()> {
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
        }
        Ok(())
    }
}
