#[path = "../src/appearance_policy.rs"]
mod appearance_policy;

use appearance_policy::{Backdrop, WindowMaterial, backdrop_policy};

#[test]
fn blur_uses_the_transient_acrylic_backdrop() {
    let policy = backdrop_policy(WindowMaterial::Blur, false);
    assert_eq!(policy.backdrop, Backdrop::Transient);
    assert!(policy.requested && policy.supported && policy.applied);
    assert_eq!(policy.reason, None);
}

#[test]
fn accessibility_preference_suppresses_blur() {
    let policy = backdrop_policy(WindowMaterial::Blur, true);
    assert_eq!(policy.backdrop, Backdrop::None);
    assert!(policy.requested && policy.supported);
    assert!(!policy.applied);
    assert!(policy.reason.is_some());
}

#[test]
fn unsupported_liquid_glass_is_not_reported_as_applied() {
    let policy = backdrop_policy(WindowMaterial::LiquidGlass, false);
    assert_eq!(policy.backdrop, Backdrop::None);
    assert!(policy.requested);
    assert!(!policy.supported && !policy.applied);
    assert!(policy.reason.is_some());
}

#[test]
fn plugin_glass_stays_unsupported_even_when_transparency_is_allowed() {
    let unsupported = backdrop_policy(WindowMaterial::LiquidGlass, false);
    for clear in [true, false] {
        let material = WindowMaterial::Glass { clear, radius: 18 };
        assert_eq!(backdrop_policy(material, false), unsupported);
        assert_eq!(backdrop_policy(material, true), unsupported);
    }
}
