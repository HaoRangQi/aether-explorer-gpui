use super::*;
use crate::views::chrome::sidebar::{CatalogItem, section_labels};
use aether_core::plugins::sidebar::SidebarLayout;
use gpui_kit::base::Scrollbar;

fn toggle<T: PartialEq>(items: &mut Vec<T>, value: T, present: bool) {
    items.retain(|item| *item != value);
    if present {
        items.push(value);
    }
}

impl Explorer {
    pub(super) fn render_sidebar_plugin_editor(
        &self,
        id: &str,
        layout: &SidebarLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let section = self.plugin_editor.section;
        let sections = layout.ordered_sections();
        let position = sections.iter().position(|s| *s == section).unwrap();
        let (zh, en) = section_labels(section);
        let toggle_id = id.to_owned();
        let add_id = id.to_owned();
        let current_id = id.to_owned();
        let items = self.sidebar_editor_items(layout, section);
        let scroll = window
            .use_keyed_state(format!("plugin-items:{id}:{}", section.id()), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let rows = items
            .iter()
            .map(|item| self.plugin_item_editor(id, layout, item, &items, cx))
            .collect::<Vec<_>>();
        div().min_w_0().w_full().max_w(px(680.)).flex().flex_col().gap_3()
            .child(div().flex().flex_wrap().gap_2().children(sections.iter().map(|candidate| {
                let chosen = *candidate;
                let (zh, en) = section_labels(chosen);
                MaterialButton::new(format!("plugin-group:{}", chosen.id()))
                    .variant(if chosen == section { ButtonVariant::Tonal } else { ButtonVariant::Outlined })
                    .button_size(ButtonSize::Small).child(self.t(zh, en))
                    .on_click(cx.listener(move |this, _, _, cx| { this.plugin_editor.section = chosen; cx.notify(); }))
                    .map(|view| crate::ui_test::probe(format!("plugin-group:{}", chosen.id()), view))
            })))
            .child(div().flex().flex_wrap().items_center().gap_2()
                .child(div().flex_1().min_w(px(100.)).font_weight(FontWeight::MEDIUM).child(self.t(zh, en)))
                .children([-1isize, 1].into_iter().map(|direction| {
                    let plugin = id.to_owned();
                    let ordered = sections.clone();
                    let action = if direction < 0 { "up" } else { "down" };
                    IconButton::new(format!("plugin-group-{action}"), icon(if direction < 0 { "arrow_upward" } else { "arrow_downward" }), self.t(if direction < 0 { "分组上移" } else { "分组下移" }, if direction < 0 { "Move group up" } else { "Move group down" }))
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(position.checked_add_signed(direction).is_none_or(|next| next >= ordered.len()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut ordered = ordered.clone();
                            if let Some(next) = position.checked_add_signed(direction).filter(|next| *next < ordered.len()) {
                                ordered.swap(position, next);
                                this.edit_plugin_layout(&plugin, |layout| layout.section_order = ordered, cx);
                            }
                        })).map(|view| crate::ui_test::probe(format!("plugin-group-{action}"), view))
                }))
                .child(div().flex().items_center().gap_2().flex_shrink_0()
                    .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("显示分组", "Show group")))
                    .child(MaterialSwitch::new("plugin-group-visible", self.t("显示分组", "Show group"))
                    .checked(!layout.hidden_sections.contains(&section))
                    .on_change(cx.listener(move |this, on: &bool, _, cx| this.edit_plugin_layout(&toggle_id, |layout| toggle(&mut layout.hidden_sections, section, !on), cx)))
                    .map(|view| crate::ui_test::probe("plugin-group-visible", view)))))
            .child(div().relative().max_h(px(320.)).child(
                div().id("plugin-items-scroll").max_h(px(320.)).overflow_y_scroll()
                    .map(|view| gpui_kit_material::components::contain_scroll(view, &scroll)).pr(px(10.))
                    .flex().flex_col().gap_1().children(rows)
                    .map(|view| crate::ui_test::probe("plugin-items-scroll", view))
            ).child(crate::views::scrollbars::on_hover(Scrollbar::vertical(&scroll), "plugin-items-scroll-area")))
            .child(div().flex().flex_wrap().gap_2()
                .child(MaterialButton::new("plugin-add-directory").variant(ButtonVariant::Tonal).icon(icon("create_new_folder"))
                    .child(self.t("添加文件夹…", "Add folder…"))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_plugin_directory(add_id.clone(), section, cx)))
                    .map(|view| crate::ui_test::probe("plugin-add-directory", view)))
                .child(MaterialButton::new("plugin-add-current").variant(ButtonVariant::Text)
                    .disabled(self.local_directory().is_none()).child(self.t("添加当前目录", "Add current folder"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(path) = this.local_directory() { this.add_plugin_directory(&current_id, section, &path, cx); }
                    })).map(|view| crate::ui_test::probe("plugin-add-current", view))))
            .child(div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("关闭开关可隐藏入口，随时重新显示。删除文件夹入口不会删除文件。", "Hide entries with the switch and restore them anytime. Removing a folder entry does not delete files.")))
            .map(|view| crate::ui_test::probe("sidebar-layout-editor", view))
            .into_any_element()
    }

    fn plugin_item_editor(
        &self,
        id: &str,
        layout: &SidebarLayout,
        item: &CatalogItem,
        items: &[CatalogItem],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let section = self.plugin_editor.section;
        let plugin = id.to_owned();
        let key = item.key.clone();
        let remove_plugin = plugin.clone();
        let remove_key = key.clone();
        let visible = !layout.hidden_items.contains(&key);
        let siblings = items
            .iter()
            .filter(|candidate| candidate.parent == item.parent)
            .map(|candidate| candidate.key.clone())
            .collect::<Vec<_>>();
        let position = siblings
            .iter()
            .position(|candidate| candidate == &key)
            .unwrap();
        let all_keys = items
            .iter()
            .map(|item| item.key.clone())
            .collect::<Vec<_>>();
        let mut row = div()
            .min_w_0()
            .h(px(44.))
            .flex_shrink_0()
            .px_2()
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(10.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOWEST))
            .when(item.parent.is_some(), |view| view.pl_5())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(14.))
                    .text_color(color(if visible {
                        ColorRole::ON_SURFACE
                    } else {
                        ColorRole::ON_SURFACE_VARIANT
                    }))
                    .child(item.label.clone()),
            )
            .children([-1isize, 1].into_iter().map(|direction| {
                let plugin = id.to_owned();
                let key = key.clone();
                let siblings = siblings.clone();
                let keys = all_keys.clone();
                let action = if direction < 0 { "up" } else { "down" };
                IconButton::new(
                    format!("plugin-item-{action}:{key}"),
                    icon(if direction < 0 {
                        "arrow_upward"
                    } else {
                        "arrow_downward"
                    }),
                    self.t(
                        if direction < 0 { "上移" } else { "下移" },
                        if direction < 0 {
                            "Move up"
                        } else {
                            "Move down"
                        },
                    ),
                )
                .button_size(ButtonSize::ExtraSmall)
                .disabled(
                    position
                        .checked_add_signed(direction)
                        .is_none_or(|next| next >= siblings.len()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(next) = position
                        .checked_add_signed(direction)
                        .filter(|next| *next < siblings.len())
                    {
                        let mut order = keys.clone();
                        let a = order.iter().position(|value| value == &key).unwrap();
                        let b = order
                            .iter()
                            .position(|value| value == &siblings[next])
                            .unwrap();
                        order.swap(a, b);
                        this.edit_plugin_layout(
                            &plugin,
                            |layout| {
                                if let Some(previous) = layout.item_order.get(&section) {
                                    let missing = previous
                                        .iter()
                                        .filter(|key| !order.contains(key))
                                        .cloned()
                                        .collect::<Vec<_>>();
                                    order.extend(missing);
                                }
                                layout.item_order.insert(section, order);
                            },
                            cx,
                        );
                    }
                }))
                .map(|view| {
                    crate::ui_test::probe(format!("plugin-item-{action}:{}", item.key), view)
                })
            }))
            .child(
                MaterialSwitch::new(
                    format!("plugin-item-visible:{key}"),
                    format!("{} {}", self.t("显示", "Show"), item.label),
                )
                .checked(visible)
                .on_change(cx.listener(move |this, on: &bool, _, cx| {
                    this.edit_plugin_layout(
                        &plugin,
                        |layout| toggle(&mut layout.hidden_items, key.clone(), !on),
                        cx,
                    );
                }))
                .map(|view| {
                    crate::ui_test::probe(format!("plugin-item-visible:{}", item.key), view)
                }),
            );
        if item.custom {
            row = row.child(
                IconButton::new(
                    format!("plugin-item-delete:{}", item.key),
                    icon("close"),
                    self.t("删除入口", "Remove entry"),
                )
                .button_size(ButtonSize::ExtraSmall)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit_plugin_layout(
                        &remove_plugin,
                        |layout| {
                            layout.items.retain(|item| item.key() != remove_key);
                            layout.hidden_items.retain(|key| key != &remove_key);
                            for order in layout.item_order.values_mut() {
                                order.retain(|key| key != &remove_key);
                            }
                        },
                        cx,
                    );
                }))
                .map(|view| {
                    crate::ui_test::probe(format!("plugin-item-delete:{}", item.key), view)
                }),
            );
        }
        row.map(|view| crate::ui_test::probe(format!("plugin-item:{}", item.key), view))
            .into_any_element()
    }
}
