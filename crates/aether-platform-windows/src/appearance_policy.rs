//! Backdrop semantics that can be checked without a Windows desktop session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowMaterial {
    #[default]
    Solid,
    Blur,
    LiquidGlass,
    Glass {
        clear: bool,
        radius: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Backdrop {
    None,
    Transient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackdropPolicy {
    pub backdrop: Backdrop,
    pub requested: bool,
    pub supported: bool,
    pub applied: bool,
    pub reason: Option<&'static str>,
}

pub(crate) fn backdrop_policy(
    material: WindowMaterial,
    reduce_transparency: bool,
) -> BackdropPolicy {
    match material {
        WindowMaterial::Solid => BackdropPolicy {
            backdrop: Backdrop::None,
            requested: false,
            supported: true,
            applied: false,
            reason: None,
        },
        WindowMaterial::Blur if reduce_transparency => BackdropPolicy {
            backdrop: Backdrop::None,
            requested: true,
            supported: true,
            applied: false,
            reason: Some("Windows accessibility settings disable window transparency"),
        },
        WindowMaterial::Blur => BackdropPolicy {
            backdrop: Backdrop::Transient,
            requested: true,
            supported: true,
            applied: true,
            reason: None,
        },
        WindowMaterial::LiquidGlass | WindowMaterial::Glass { .. } => BackdropPolicy {
            backdrop: Backdrop::None,
            requested: true,
            supported: false,
            applied: false,
            reason: Some("Liquid Glass is not available on Windows"),
        },
    }
}
