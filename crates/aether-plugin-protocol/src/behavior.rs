//! 可重载的版本化行为。每个值只携带该槽需要的输入，不能发起其他调用。
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum Target {
    #[serde(rename = "window.material.v1")]
    WindowMaterial,
    #[serde(rename = "surface.style.v1")]
    SurfaceStyle,
}

impl Target {
    pub fn id(self) -> &'static str {
        match self {
            Self::WindowMaterial => "window.material.v1",
            Self::SurfaceStyle => "surface.style.v1",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Around,
    Proxy,
    Replace,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub target: Target,
    pub mode: Mode,
    pub priority: i8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Value {
    Window {
        effect: u8,
        radius: u8,
    },
    Surface {
        strength: u8,
        dispersion: u8,
        saturation: u8,
        brightness: u8,
        rim: u8,
    },
}

impl Value {
    pub fn target(self) -> Target {
        match self {
            Self::Window { .. } => Target::WindowMaterial,
            Self::Surface { .. } => Target::SurfaceStyle,
        }
    }

    pub fn valid(self) -> bool {
        match self {
            Self::Window { effect, radius } => {
                (effect <= 1 && radius <= 64) || (effect == 2 && radius == 0)
            }
            Self::Surface {
                strength,
                dispersion,
                saturation,
                brightness,
                rim,
            } => {
                strength <= 100
                    && dispersion <= 15
                    && saturation <= 200
                    && brightness <= 200
                    && rim <= 100
            }
        }
    }
}
