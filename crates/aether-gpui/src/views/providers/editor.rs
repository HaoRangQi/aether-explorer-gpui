use super::*;
use crate::i18n::tr;
use aether_core::{
    ai::{ProviderKind, magpie},
    secrets::{SecretChange, SecretString},
};

#[derive(Default)]
pub(crate) struct ModelPicker {
    pub selected: String,
    pub models: Vec<String>,
    pub open: bool,
    pub loading: bool,
    pub loaded: bool,
    pub error: Option<String>,
    generation: u64,
    cancel: CancelToken,
    identity: Option<Identity>,
}

#[derive(PartialEq, Eq)]
struct Identity {
    kind: ProviderKind,
    url: String,
    key: String,
    clear: bool,
}

impl ModelPicker {
    pub fn invalidate(&mut self) {
        self.cancel.cancel();
        self.generation = self.generation.wrapping_add(1);
        self.loading = false;
        self.loaded = false;
        self.models.clear();
        self.error = None;
        self.identity = None;
    }
    pub fn reset(&mut self) {
        self.invalidate();
        self.open = false;
        self.selected.clear();
    }
}

impl Explorer {
    pub(crate) fn start_provider_draft(
        &mut self,
        kind: ProviderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut name = self.input("provider-name", cx);
        if self.provider_editing.is_none()
            && self.provider_kind == ProviderKind::Ollama
            && name == "Ollama"
        {
            name.clear();
        }
        self.provider_kind = kind;
        self.provider_picker.reset();
        self.provider_key_visible = false;
        self.provider_clear_secret = false;
        let mut url = "";
        if kind == ProviderKind::Ollama {
            if name.trim().is_empty() {
                name = "Ollama".into();
            }
            url = ProviderKind::OLLAMA_URL;
        }
        for (key, value) in [
            ("provider-name", name.as_str()),
            ("provider-url", url),
            ("provider-key", ""),
            ("provider-model-search", ""),
        ] {
            self.form[key].update(cx, |input, cx| {
                input.set_value(value.to_owned(), window, cx)
            });
        }
        self.remember_provider_identity(cx);
    }

    fn provider_identity(&self, cx: &App) -> Identity {
        Identity {
            kind: self.provider_kind,
            url: self.input("provider-url", cx),
            key: self.input("provider-key", cx),
            clear: self.provider_clear_secret,
        }
    }

    pub(crate) fn provider_input_changed(&mut self, cx: &mut Context<Self>) {
        if self
            .provider_picker
            .identity
            .as_ref()
            .is_some_and(|identity| *identity != self.provider_identity(cx))
        {
            self.provider_picker.reset();
        }
        cx.notify();
    }

    pub(crate) fn remember_provider_identity(&mut self, cx: &App) {
        self.provider_picker.identity = Some(self.provider_identity(cx));
    }

    pub(crate) fn provider_draft(&self, cx: &App) -> ProviderConfig {
        let mut provider = self
            .provider_editing
            .clone()
            .unwrap_or_else(|| ProviderConfig::new("", self.provider_kind));
        provider.name = self.input("provider-name", cx).trim().to_owned();
        provider.base_url = self.input("provider-url", cx).trim().to_owned();
        provider.kind = self.provider_kind;
        provider.model = self.provider_picker.selected.clone();
        provider
    }

    pub(crate) fn provider_secret_change(&self, cx: &App) -> SecretChange {
        let key = self.input("provider-key", cx);
        if self.provider_clear_secret {
            SecretChange::Clear
        } else if key.is_empty() {
            SecretChange::Keep
        } else {
            SecretChange::Set(SecretString::new(key))
        }
    }

    pub(crate) fn refresh_provider_models(&mut self, cx: &mut Context<Self>) {
        self.provider_picker.invalidate();
        self.provider_picker.loading = true;
        self.provider_picker.cancel = CancelToken::new();
        self.remember_provider_identity(cx);
        let generation = self.provider_picker.generation;
        let cancel = self.provider_picker.cancel.clone();
        let mut provider = self.provider_draft(cx);
        if provider.name.is_empty() {
            provider.name = "Model discovery".into();
        }
        let change = self.provider_secret_change(cx);
        let service = self.services.ai.clone();
        self.job(
            move || {
                service
                    .draft_models(&provider, change, &cancel)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, cx| {
                if this.dialog != Some(Dialog::Provider)
                    || this.provider_picker.generation != generation
                {
                    return;
                }
                if this.provider_picker.identity.as_ref() != Some(&this.provider_identity(cx)) {
                    this.provider_picker.reset();
                    return;
                }
                this.provider_picker.loading = false;
                match result {
                    Ok(models) => {
                        if this.provider_kind == ProviderKind::Ollama
                            && this.provider_editing.is_none()
                            && this.provider_picker.selected.is_empty()
                            && let [only] = models.as_slice()
                        {
                            this.provider_picker.selected = only.clone();
                        }
                        this.provider_picker.loaded = true;
                        this.provider_picker.models = models;
                        this.provider_picker.open = true;
                    }
                    Err(error) => this.provider_picker.error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn use_magpie(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.provider_picker.reset();
        self.provider_kind = ProviderKind::OpenAi;
        self.provider_clear_secret = false;
        for (field, value) in [
            ("provider-name", "Magpie"),
            ("provider-url", ""),
            ("provider-key", magpie::APP_LABEL),
            ("provider-model-search", ""),
        ] {
            self.form[field].update(cx, |input, cx| input.set_value(value, window, cx));
        }
        self.provider_picker.loading = true;
        self.remember_provider_identity(cx);
        self.provider_picker.cancel = CancelToken::new();
        let cancel = self.provider_picker.cancel.clone();
        let generation = self.provider_picker.generation;
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| self.paths.home.join(".config"));
        let handle = window.window_handle();
        self.job(
            move || magpie::discover(&config, &cancel).map_err(crate::i18n::UiError::from),
            move |this, result, cx| {
                if this.dialog != Some(Dialog::Provider)
                    || this.provider_picker.generation != generation
                {
                    return;
                }
                this.provider_picker.loading = false;
                match result {
                    Ok(url) => {
                        // 表单字段的更新必须使用原生窗口，之后再启动模型请求。
                        let entity = cx.entity();
                        cx.defer(move |cx| {
                            let _ = handle.update(cx, |_, window, cx| {
                                entity.update(cx, |this, cx| {
                                    if this.dialog != Some(Dialog::Provider)
                                        || this.provider_picker.generation != generation
                                    {
                                        return;
                                    }
                                    this.form["provider-url"]
                                        .update(cx, |input, cx| input.set_value(url, window, cx));
                                    this.refresh_provider_models(cx);
                                })
                            });
                        });
                    }
                    Err(error) => this.provider_picker.error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn render_provider_content(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        (ProviderKind::Ollama, "Ollama", "provider-kind-ollama"),
                        (ProviderKind::OpenAi, "OpenAI", "provider-kind-openai"),
                        (ProviderKind::Claude, "Claude", "provider-kind-claude"),
                    ]
                    .into_iter()
                    .map(|(kind, label, id)| {
                        MaterialButton::new(id)
                            .variant(if self.provider_kind == kind {
                                ButtonVariant::Tonal
                            } else {
                                ButtonVariant::Outlined
                            })
                            .disabled(self.dialog_busy)
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if this.provider_kind == kind {
                                    return;
                                }
                                this.start_provider_draft(kind, window, cx);
                                cx.notify();
                            }))
                            .map(|element| crate::ui_test::probe(id, element))
                    }),
                ),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(tr("Ollama 本地优先；第三方模型推荐使用 Magpie 网关。")),
            )
            .child(
                MaterialButton::new("provider-magpie")
                    .variant(ButtonVariant::Tonal)
                    .icon(icon("hub"))
                    .child(tr("接入 Magpie 网关"))
                    .disabled(self.dialog_busy || self.provider_picker.loading)
                    .on_click(cx.listener(|this, _, window, cx| this.use_magpie(window, cx)))
                    .map(|element| crate::ui_test::probe("provider-magpie", element)),
            )
            .child(
                TextField::new("provider-name-field", &self.form["provider-name"])
                    .label(tr("名称"))
                    .disabled(self.dialog_busy)
                    .outlined()
                    .w_full(),
            )
            .child(
                TextField::new("provider-url-field", &self.form["provider-url"])
                    .label(tr("API 地址"))
                    .placeholder(match self.provider_kind {
                        ProviderKind::Ollama => ProviderKind::OLLAMA_URL,
                        ProviderKind::OpenAi => "https://api.openai.com/v1",
                        ProviderKind::Claude => "https://api.anthropic.com",
                    })
                    .disabled(self.dialog_busy)
                    .outlined()
                    .w_full(),
            )
            .child(
                TextField::new("provider-key-field", &self.form["provider-key"])
                    .label(tr(if self.provider_editing.is_some() {
                        "API Key（留空保留已有凭据）"
                    } else if self.provider_kind == ProviderKind::Ollama {
                        "API Key（可选）"
                    } else {
                        "API Key"
                    }))
                    .disabled(self.dialog_busy || self.provider_clear_secret)
                    .outlined()
                    .input_type(if self.provider_key_visible {
                        TextFieldInputType::Text
                    } else {
                        TextFieldInputType::Password
                    })
                    .trailing_icon(
                        IconButton::new(
                            "provider-key-visibility",
                            icon(if self.provider_key_visible {
                                "visibility_off"
                            } else {
                                "visibility"
                            }),
                            tr(if self.provider_key_visible {
                                "隐藏 API Key"
                            } else {
                                "显示 API Key"
                            }),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.provider_key_visible = !this.provider_key_visible;
                            cx.notify();
                        })),
                    )
                    .w_full(),
            )
            .when(self.provider_editing.is_some(), |d| {
                d.child(
                    MaterialSwitch::new("clear-provider-secret", tr("清除已保存的 API Key"))
                        .show_label(true)
                        .checked(self.provider_clear_secret)
                        .disabled(self.dialog_busy)
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            this.provider_clear_secret = *on;
                            this.provider_input_changed(cx);
                        })),
                )
            })
            .child(self.render_model_picker(cx))
            .into_any_element()
    }

    fn render_model_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = self
            .input("provider-model-search", cx)
            .trim()
            .to_lowercase();
        let options: Vec<_> = self
            .provider_picker
            .models
            .iter()
            .filter(|model| model.to_lowercase().contains(&query))
            .cloned()
            .collect();
        let empty = if self.provider_picker.loading {
            "正在获取模型…"
        } else if !query.is_empty() {
            "没有匹配的模型"
        } else if self.provider_picker.loaded {
            "提供商没有返回可用模型"
        } else {
            "点击刷新获取模型列表"
        };
        let search = TextField::new(
            "provider-model-search-field",
            &self.form["provider-model-search"],
        )
        .placeholder(tr("搜索模型"))
        .density(TextFieldDensity::Compact)
        .outlined()
        .w_full()
        .map(|element| crate::ui_test::probe("provider-model-search-field", element));
        let menu = MaterialMenu::new("provider-model-menu")
            .group(MenuGroup::new().custom_row(div().px_2().child(search), 56.))
            .group(MenuGroup::new().items(options.iter().map(|model| {
                let chosen = model.clone();
                MaterialMenuItem::new(model.clone())
                    .selected(self.provider_picker.selected == *model)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.provider_picker.selected = chosen.clone();
                        this.provider_picker.open = false;
                        this.dialog_error = None;
                        cx.notify();
                    }))
            })))
            .when(options.is_empty(), |menu| {
                menu.item(MaterialMenuItem::new(tr(empty)).disabled(true))
            });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div().flex_1().min_w_0().child(
                            ExposedDropdown::new("provider-model-field", tr("模型"))
                                .value(if self.provider_picker.selected.is_empty() {
                                    tr("选择一个模型")
                                } else {
                                    self.provider_picker.selected.clone()
                                })
                                .menu(menu)
                                .full_width()
                                .menu_max_height(280.)
                                .disabled(self.dialog_busy)
                                .open(self.provider_picker.open)
                                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                    this.provider_picker.open = *open;
                                    cx.notify();
                                }))
                                .map(|element| {
                                    crate::ui_test::probe("provider-model-field", element)
                                }),
                        ),
                    )
                    .child(
                        IconButton::new(
                            "provider-model-refresh",
                            icon("refresh"),
                            tr("刷新模型列表"),
                        )
                        .variant(IconButtonVariant::Tonal)
                        .disabled(self.dialog_busy || self.provider_picker.loading)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_provider_models(cx)))
                        .map(|element| crate::ui_test::probe("provider-model-refresh", element)),
                    ),
            )
            .when(self.provider_picker.loading, |d| {
                d.child(div().text_size(px(12.)).child(tr("正在获取模型…")))
            })
            .when_some(self.provider_picker.error.as_ref(), |d, error| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .text_color(color(ColorRole::ERROR))
                        .child(error.clone()),
                )
            })
            .when(
                self.provider_picker.loaded && self.provider_picker.models.is_empty(),
                |d| d.child(div().text_size(px(12.)).child(tr("提供商没有返回可用模型"))),
            )
            .into_any_element()
    }
}
