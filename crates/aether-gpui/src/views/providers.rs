use crate::{
    app::{Dialog, Explorer},
    views::icon,
};
use aether_core::{CancelToken, ai::ProviderConfig};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
impl Explorer {
    pub fn render_provider_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.t("AI 提供商", "AI providers")),
            )
            .child(
                div()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "选中的文件与整理指令将发送到你选择的提供商。",
                        "Selected files and instructions are sent to your chosen provider.",
                    )),
            )
            .child(
                MaterialButton::new("add-ai-provider")
                    .variant(ButtonVariant::Tonal)
                    .icon(icon("add"))
                    .child(self.t("添加提供商", "Add provider"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_dialog(Dialog::Provider, window, cx)
                    })),
            )
            .children(
                self.ai_providers
                    .iter()
                    .cloned()
                    .enumerate()
                    .map(|(index, provider)| {
                        let edit = provider.clone();
                        let test = provider.clone();
                        let models = provider.clone();
                        let id = provider.id.clone();
                        let delete_id = id.clone();
                        div()
                            .p_5()
                            .rounded(px(20.))
                            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(icon("auto_awesome").color(color(ColorRole::PRIMARY)))
                                    .child(
                                        div()
                                            .flex_1()
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(provider.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .text_color(color(
                                                        ColorRole::ON_SURFACE_VARIANT,
                                                    ))
                                                    .child(format!(
                                                        "{:?} · {}",
                                                        provider.kind, provider.model
                                                    )),
                                            ),
                                    )
                                    .child(
                                        MaterialButton::new(("activate-provider", index))
                                            .variant(
                                                if self.settings.string("aiActiveProvider") == id {
                                                    ButtonVariant::Tonal
                                                } else {
                                                    ButtonVariant::Outlined
                                                },
                                            )
                                            .child(
                                                if self.settings.string("aiActiveProvider") == id {
                                                    "使用中"
                                                } else {
                                                    "设为默认"
                                                },
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_setting(
                                                    "aiActiveProvider",
                                                    id.clone().into(),
                                                    cx,
                                                )
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        MaterialButton::new(("edit-provider", index))
                                            .variant(ButtonVariant::Text)
                                            .icon(icon("edit"))
                                            .child("编辑")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.edit_provider(edit.clone(), window, cx)
                                            })),
                                    )
                                    .child(
                                        MaterialButton::new(("test-provider", index))
                                            .variant(ButtonVariant::Text)
                                            .child("测试连接")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let service = this.services.ai.clone();
                                                let provider = test.clone();
                                                this.show_notice("正在测试连接…".into(), cx);
                                                this.job(
                                                    move || {
                                                        service
                                                            .test(&provider, &CancelToken::new())
                                                            .map_err(|e| e.to_string())
                                                    },
                                                    |this, result, cx| match result {
                                                        Ok(()) => {
                                                            this.show_notice("连接成功".into(), cx)
                                                        }
                                                        Err(error) => this.error = Some(error),
                                                    },
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        MaterialButton::new(("models-provider", index))
                                            .variant(ButtonVariant::Text)
                                            .child("获取模型")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let service = this.services.ai.clone();
                                                let provider = models.clone();
                                                this.job(
                                                    move || {
                                                        service
                                                            .models(&provider, &CancelToken::new())
                                                            .map_err(|e| e.to_string())
                                                    },
                                                    |this, result, cx| match result {
                                                        Ok(models) => {
                                                            this.show_notice(
                                                                format!(
                                                                    "可用模型：{}",
                                                                    models.join("、")
                                                                ),
                                                                cx,
                                                            );
                                                            this.provider_models = models;
                                                        }
                                                        Err(error) => this.error = Some(error),
                                                    },
                                                    cx,
                                                );
                                            })),
                                    )
                                    .child(
                                        IconButton::new(
                                            ("delete-provider", index),
                                            icon("delete"),
                                            "删除提供商",
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                let service = this.services.ai.clone();
                                                let id = delete_id.clone();
                                                this.job(
                                                    move || {
                                                        service
                                                            .delete_provider(&id)
                                                            .map_err(|e| e.to_string())
                                                    },
                                                    |this, result, cx| match result {
                                                        Ok(()) => {
                                                            this.bootstrap_providers(cx);
                                                            this.reload_settings(cx);
                                                        }
                                                        Err(error) => this.error = Some(error),
                                                    },
                                                    cx,
                                                );
                                            }),
                                        ),
                                    ),
                            )
                            .into_any_element()
                    }),
            )
            .into_any_element()
    }
    pub fn edit_provider(
        &mut self,
        provider: ProviderConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_dialog(Dialog::Provider, window, cx);
        self.provider_kind = provider.kind;
        for (key, value) in [
            ("provider-name", provider.name.clone()),
            ("provider-url", provider.base_url.clone()),
            ("provider-model", provider.model.clone()),
            ("provider-key", String::new()),
        ] {
            self.form[key].update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.provider_editing = Some(provider);
        cx.notify();
    }
    pub fn bootstrap_connections(&self, cx: &mut Context<Self>) {
        let service = self.services.remote.clone();
        self.job(
            move || service.connections().map_err(|e| e.to_string()),
            |this, result, _| match result {
                Ok(connections) => this.remote_connections = connections,
                Err(error) => this.error = Some(error),
            },
            cx,
        );
    }
}
