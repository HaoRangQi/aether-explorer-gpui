use super::*;
use crate::views::interaction::DragBadge;

pub(super) fn move_to<T: PartialEq>(items: &mut Vec<T>, source: &T, target: &T) -> bool {
    let Some(from) = items.iter().position(|item| item == source) else {
        return false;
    };
    let Some(to) = items.iter().position(|item| item == target) else {
        return false;
    };
    if from == to {
        return false;
    }
    let item = items.remove(from);
    items.insert(to, item);
    true
}

pub(super) fn drag_handle<T: 'static>(id: String, label: String, value: T) -> AnyElement {
    crate::ui_test::probe(
        id.clone(),
        div()
            .id(id)
            .size(px(28.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::OpenHand)
            .role(accesskit::Role::Label)
            .aria_label(label.clone())
            .on_drag(value, move |_, _, _, cx| {
                cx.new(|_| DragBadge(label.clone()))
            })
            .child(
                icon("drag_indicator")
                    .size(px(20.))
                    .color(color(ColorRole::ON_SURFACE_VARIANT)),
            ),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::move_to;

    #[test]
    fn drop_moves_to_target_in_both_directions_and_keeps_every_item() {
        let mut order = vec!["name", "modified", "size", "kind"];
        assert!(move_to(&mut order, &"name", &"kind"));
        assert_eq!(order, ["modified", "size", "kind", "name"]);
        assert!(move_to(&mut order, &"name", &"modified"));
        assert_eq!(order, ["name", "modified", "size", "kind"]);
        assert!(!move_to(&mut order, &"name", &"name"));
        assert!(!move_to(&mut order, &"missing", &"kind"));
        assert!(!move_to(&mut order, &"name", &"missing"));
    }
}
