pub(crate) mod backdrop;
pub(crate) mod optics;
pub(crate) mod scheduler;
pub(crate) mod surface;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassSource {
    Native,
    Wallpaper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassBackend {
    Solid,
    Native,
    WallpaperLens,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassReason {
    Disabled,
    ReduceTransparency,
    IncreaseContrast,
    NativeUnsupported,
    NativeFailed,
    MissingWallpaper,
    Loading,
    ImageFailed,
    OverBudget,
    Readability,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GlassSystemPolicy {
    pub reduce_transparency: bool,
    pub increase_contrast: bool,
    pub reduce_motion: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WallpaperPhase {
    Loading,
    Prepared,
    PaintReady,
    Visible,
    ImageFailed,
    OverBudget,
    Readability,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassInputs {
    pub enabled: bool,
    pub source: GlassSource,
    pub policy: GlassSystemPolicy,
    pub native_supported: bool,
    pub native_applied: bool,
    pub wallpaper_present: bool,
    pub wallpaper_phase: WallpaperPhase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassDecision {
    pub requested: GlassBackend,
    pub effective: GlassBackend,
    pub reason: Option<GlassReason>,
}

pub(crate) fn resolve_glass(input: GlassInputs) -> GlassDecision {
    let requested = match (input.enabled, input.source) {
        (false, _) => GlassBackend::Solid,
        (true, GlassSource::Native) => GlassBackend::Native,
        (true, GlassSource::Wallpaper) => GlassBackend::WallpaperLens,
    };
    let reason = if !input.enabled {
        Some(GlassReason::Disabled)
    } else if input.policy.reduce_transparency {
        Some(GlassReason::ReduceTransparency)
    } else if input.policy.increase_contrast {
        Some(GlassReason::IncreaseContrast)
    } else {
        match input.source {
            GlassSource::Native if !input.native_supported => Some(GlassReason::NativeUnsupported),
            GlassSource::Native if !input.native_applied => Some(GlassReason::NativeFailed),
            GlassSource::Native => None,
            GlassSource::Wallpaper if !input.wallpaper_present => {
                Some(GlassReason::MissingWallpaper)
            }
            GlassSource::Wallpaper => match input.wallpaper_phase {
                WallpaperPhase::Loading | WallpaperPhase::Prepared | WallpaperPhase::PaintReady => {
                    Some(GlassReason::Loading)
                }
                WallpaperPhase::Visible => None,
                WallpaperPhase::ImageFailed => Some(GlassReason::ImageFailed),
                WallpaperPhase::OverBudget => Some(GlassReason::OverBudget),
                WallpaperPhase::Readability => Some(GlassReason::Readability),
            },
        }
    };
    GlassDecision {
        requested,
        effective: if reason.is_some() {
            GlassBackend::Solid
        } else {
            requested
        },
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled(source: GlassSource) -> GlassInputs {
        GlassInputs {
            enabled: true,
            source,
            policy: GlassSystemPolicy::default(),
            native_supported: true,
            native_applied: true,
            wallpaper_present: true,
            wallpaper_phase: WallpaperPhase::Visible,
        }
    }

    fn fallback(requested: GlassBackend, reason: GlassReason) -> GlassDecision {
        GlassDecision {
            requested,
            effective: GlassBackend::Solid,
            reason: Some(reason),
        }
    }

    #[test]
    fn decision_priority_table_preserves_the_requested_source() {
        let native = enabled(GlassSource::Native);
        let wallpaper = enabled(GlassSource::Wallpaper);
        let both_preferences = GlassSystemPolicy {
            reduce_transparency: true,
            increase_contrast: true,
            reduce_motion: false,
        };
        for (name, input, expected) in [
            (
                "disabled precedes system preferences",
                GlassInputs {
                    enabled: false,
                    policy: both_preferences,
                    ..wallpaper
                },
                fallback(GlassBackend::Solid, GlassReason::Disabled),
            ),
            (
                "reduce transparency precedes contrast",
                GlassInputs {
                    policy: both_preferences,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::ReduceTransparency),
            ),
            (
                "reduce transparency keeps wallpaper requested",
                GlassInputs {
                    policy: both_preferences,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::ReduceTransparency),
            ),
            (
                "contrast precedes missing wallpaper",
                GlassInputs {
                    policy: GlassSystemPolicy {
                        increase_contrast: true,
                        ..GlassSystemPolicy::default()
                    },
                    wallpaper_present: false,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::IncreaseContrast),
            ),
            (
                "unsupported native never selects wallpaper",
                GlassInputs {
                    native_supported: false,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::NativeUnsupported),
            ),
            (
                "failed native never selects wallpaper",
                GlassInputs {
                    native_applied: false,
                    ..native
                },
                fallback(GlassBackend::Native, GlassReason::NativeFailed),
            ),
            (
                "native ignores wallpaper failures",
                GlassInputs {
                    wallpaper_present: false,
                    wallpaper_phase: WallpaperPhase::ImageFailed,
                    ..native
                },
                GlassDecision {
                    requested: GlassBackend::Native,
                    effective: GlassBackend::Native,
                    reason: None,
                },
            ),
            (
                "missing wallpaper precedes image failure and native availability",
                GlassInputs {
                    wallpaper_present: false,
                    wallpaper_phase: WallpaperPhase::ImageFailed,
                    ..wallpaper
                },
                fallback(GlassBackend::WallpaperLens, GlassReason::MissingWallpaper),
            ),
            (
                "visible wallpaper is the sole effective backend",
                wallpaper,
                GlassDecision {
                    requested: GlassBackend::WallpaperLens,
                    effective: GlassBackend::WallpaperLens,
                    reason: None,
                },
            ),
        ] {
            assert_eq!(resolve_glass(input), expected, "{name}");
        }
    }

    #[test]
    fn wallpaper_only_becomes_effective_after_visible_paint_feedback() {
        for (phase, reason) in [
            (WallpaperPhase::Loading, GlassReason::Loading),
            (WallpaperPhase::Prepared, GlassReason::Loading),
            (WallpaperPhase::PaintReady, GlassReason::Loading),
            (WallpaperPhase::ImageFailed, GlassReason::ImageFailed),
            (WallpaperPhase::OverBudget, GlassReason::OverBudget),
            (WallpaperPhase::Readability, GlassReason::Readability),
        ] {
            assert_eq!(
                resolve_glass(GlassInputs {
                    wallpaper_phase: phase,
                    ..enabled(GlassSource::Wallpaper)
                }),
                fallback(GlassBackend::WallpaperLens, reason),
                "{phase:?}"
            );
        }
    }

    #[test]
    fn reduce_motion_does_not_change_the_material_decision() {
        for source in [GlassSource::Native, GlassSource::Wallpaper] {
            for native_supported in [false, true] {
                for native_applied in [false, true] {
                    for phase in [WallpaperPhase::Loading, WallpaperPhase::Visible] {
                        let input = GlassInputs {
                            native_supported,
                            native_applied,
                            wallpaper_phase: phase,
                            ..enabled(source)
                        };
                        assert_eq!(
                            resolve_glass(GlassInputs {
                                policy: GlassSystemPolicy {
                                    reduce_motion: true,
                                    ..input.policy
                                },
                                ..input
                            }),
                            resolve_glass(input)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn decisions_never_fall_back_to_the_other_glass_source() {
        for source in [GlassSource::Native, GlassSource::Wallpaper] {
            for (native_supported, native_applied, wallpaper_present) in [
                (false, false, false),
                (false, false, true),
                (false, true, false),
                (false, true, true),
                (true, false, false),
                (true, false, true),
                (true, true, false),
                (true, true, true),
            ] {
                for wallpaper_phase in [
                    WallpaperPhase::Loading,
                    WallpaperPhase::Prepared,
                    WallpaperPhase::PaintReady,
                    WallpaperPhase::Visible,
                    WallpaperPhase::ImageFailed,
                    WallpaperPhase::OverBudget,
                    WallpaperPhase::Readability,
                ] {
                    let input = GlassInputs {
                        native_supported,
                        native_applied,
                        wallpaper_present,
                        wallpaper_phase,
                        ..enabled(source)
                    };
                    let decision = resolve_glass(input);
                    let requested = match source {
                        GlassSource::Native => GlassBackend::Native,
                        GlassSource::Wallpaper => GlassBackend::WallpaperLens,
                    };
                    assert_eq!(decision.requested, requested, "{input:?}");
                    assert!(
                        decision.effective == GlassBackend::Solid
                            || decision.effective == requested,
                        "{input:?}: {decision:?}"
                    );
                    assert_eq!(
                        decision.reason.is_none(),
                        decision.effective != GlassBackend::Solid,
                        "{input:?}: {decision:?}"
                    );
                }
            }
        }
    }
}
