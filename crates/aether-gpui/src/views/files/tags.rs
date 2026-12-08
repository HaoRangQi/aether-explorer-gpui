use super::*;
use crate::state::tags::TAG_COLORS;
use aether_core::Location;

impl Explorer {
    /// 只消费已有标签投影，名称、颜色与侧栏共用同一份定义。
    pub(crate) fn file_tag_marks(
        &self,
        location: &Location,
        context: &str,
        zoom: f32,
    ) -> Option<AnyElement> {
        let assigned = self.sidebar.tags_for(location);
        if assigned.is_empty() {
            return None;
        }
        let tags = TAG_COLORS
            .iter()
            .filter(|tag| assigned.iter().any(|id| id == tag.id))
            .collect::<Vec<_>>();
        if tags.is_empty() {
            return None;
        }
        let label = tags
            .iter()
            .map(|tag| self.t(tag.zh, tag.en))
            .collect::<Vec<_>>()
            .join(" · ");
        let id = format!("file-tags:{context}:{}", location.stable_key());
        let diameter = (9. * zoom).clamp(7., 14.);
        Some(
            MaterialTooltip::plain(format!("{id}:tooltip"), label.clone())
                .trigger(
                    div()
                        .id(id.clone())
                        .role(accesskit::Role::Label)
                        .aria_label(label)
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .children(tags.into_iter().enumerate().map(|(index, tag)| {
                            crate::ui_test::probe(
                                format!("{id}:{}", tag.id),
                                div()
                                    .size(px(diameter))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .when(index > 0, |dot| dot.ml(px(-2.)))
                                    .border_1()
                                    .border_color(color(ColorRole::SURFACE))
                                    .bg(rgb(tag.rgb)),
                            )
                        }))
                        .map(|view| crate::ui_test::probe(id, view)),
                )
                .into_any_element(),
        )
    }
}
