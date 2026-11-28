use gpui_kit_material::tokens::typography::{set_font_family, TypeRole};

#[test]
fn application_font_override_applies_to_all_type_roles_and_resets() {
    set_font_family(Some("PingFang SC".into()));
    for role in TypeRole::ALL {
        assert_eq!(role.scale().resolved_font_family().as_ref(), "PingFang SC");
    }
    set_font_family(None);
    assert_eq!(TypeRole::BodyMedium.scale().resolved_font_family().as_ref(), "Roboto");
}
