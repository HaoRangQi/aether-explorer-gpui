use super::*;

fn tile(index: usize, name: String, mark: AnyElement) -> MaterialButton {
    let tokens = theme::tokens();
    MaterialButton::new(("home-tag", index))
        .variant(ButtonVariant::Tonal)
        .tone(ButtonTone::Neutral)
        .bg(tokens.block)
        .text_color(tokens.text)
        .hover(move |style| {
            style.bg(gpui_kit_material::tokens::state::hovered(
                tokens.block,
                tokens.text,
            ))
        })
        .shape(ButtonShape::Square)
        .w_full()
        .min_w_0()
        .h(px(48.))
        .rounded(px(16.))
        .px_3()
        .gap_2()
        .justify_start()
        .accessibility_label(name.clone())
        .child(mark)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(theme::text_size(13.))
                .font_weight(theme::font_weight(FontWeight::MEDIUM))
                .child(name),
        )
}

impl Explorer {
    pub(super) fn home_tag(
        &self,
        index: usize,
        tag: &crate::state::tags::TagColor,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let location = Location::Collection(CollectionId::Tag(TagId(tag.id.into())));
        let mark = div()
            .size(px(18.))
            .flex_shrink_0()
            .rounded_full()
            .bg(rgb(tag.rgb))
            .into_any_element();
        crate::ui_test::probe(
            ("home-tag", index),
            tile(index, self.t(tag.zh, tag.en), mark).on_click(
                cx.listener(move |this, _, window, cx| this.navigate(location.clone(), window, cx)),
            ),
        )
        .into_any_element()
    }

    pub(super) fn home_all_tags(&self, cx: &mut Context<Self>) -> AnyElement {
        let tags = self.sidebar.custom_tags();
        let mut menu = crate::views::contextmenu::themed_menu("home-tags-menu").width(240.);
        for (index, tag) in tags.iter().enumerate() {
            let tag = tag.clone();
            menu = menu.item(
                MaterialMenuItem::new(tag.clone())
                    .leading(crate::ui_test::probe(
                        ("home-custom-tag", index),
                        icon("label"),
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.home.all_tags_open = false;
                        this.navigate(
                            Location::Collection(CollectionId::Tag(TagId(tag.clone()))),
                            window,
                            cx,
                        );
                    })),
            );
        }
        if tags.is_empty() {
            menu = menu.item(
                MaterialMenuItem::new(self.t("暂无自定义标签", "No custom tags yet"))
                    .disabled(true),
            );
        }
        MenuPopup::new(
            "home-all-tags",
            crate::ui_test::probe(
                ("home-tag", 7usize),
                tile(
                    7,
                    self.t("所有标签…", "All tags…"),
                    icon("label").size(px(18.)).into_any_element(),
                ),
            ),
            menu,
        )
        .open(self.home.all_tags_open)
        .on_open_change(cx.listener(|this, open, _, cx| {
            this.home.all_tags_open = *open;
            if *open {
                this.refresh_sidebar_tags(cx);
            }
            cx.notify();
        }))
        .into_any_element()
    }
}
