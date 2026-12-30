mod grammar;
use super::{
    Scope,
    organize::Mode,
    review::{muted, row},
    *,
};
use crate::{i18n::Language, ui_test::probe, views::icon};
use aether_core::{
    ai::AiPlan,
    plans::recipes::{Action, Recipe},
    settings::recipes::{self, saved},
};
use gpui_kit::prelude::*;
use gpui_kit_material::prelude::*;

impl Explorer {
    pub(super) fn recipe_scope_current(&self) -> bool {
        self.organize_root().is_some()
            && !self.tab().home
            && Some(&self.tab().pane().location) == self.dialog_location.as_ref()
    }
    pub(super) fn input_recipe(&self, cx: &App) -> Option<Recipe> {
        grammar::parse(&self.input("organize-rule", cx))
    }
    // 一个范围在整个审阅期间保持不变。只在输入变化时计数，不在绘制期间扫描文件。
    pub(super) fn update_recipe_count(&mut self, cx: &App) {
        self.ai_settings.organizer.recipe_hit_count = self.input_recipe(cx).and_then(|rule| {
            let root = self.organize_root()?;
            let today = chrono::Local::now().date_naive();
            Some(
                self.ai_settings
                    .organizer
                    .sources
                    .iter()
                    .filter_map(|source| source.candidate(&root))
                    .filter(|file| rule.matches(file, today))
                    .count(),
            )
        });
    }

    pub(crate) fn recipe_changed(&mut self, cx: &mut Context<Self>) {
        if self.ai_settings.scope == Scope::Organize
            && self.ai_settings.organizer.mode == Mode::Recipe
        {
            self.invalidate_ai();
            self.update_recipe_count(cx);
            cx.notify();
        }
    }
    fn load_recipe(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.form["organize-rule"]
            .update(cx, |input, cx| input.set_value(text.to_owned(), window, cx));
        self.recipe_changed(cx);
        self.form["organize-rule"]
            .focus_handle(cx)
            .focus(window, cx);
        self.assets.dialog_scroll.set_offset(Point::default());
    }
    fn toggle_recipe(&mut self, recipe: &Recipe, cx: &mut Context<Self>) {
        if self.settings_edit_in_progress() {
            return;
        }
        let mut entries = saved(&self.settings);
        if let Some(i) = entries.iter().position(|r| r == recipe) {
            entries.remove(i);
            if entries.is_empty() {
                self.ai_settings.organizer.recipes_open = false;
            }
        } else if entries.len() >= recipes::LIMIT {
            self.dialog_error = Some(self.t(
                "最多收藏 16 条规则，请先移除一条。",
                "Remove a rule first (16 maximum).",
            ));
            cx.notify();
            return;
        } else {
            entries.insert(0, recipe.clone());
        }
        self.dialog_error = None;
        self.set_setting("fileRecipes", serde_json::json!(entries), cx);
        cx.notify();
    }

    pub(super) fn save_numbering(
        &self,
        plan: &AiPlan,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let numbering = plan.numbering()?;
        // 只转换宿主已经验证的编号参数，不把模型的原话、源路径或权限存入规则。
        let rule = Recipe {
            filter: Default::default(),
            action: Action::Number {
                prefix: numbering.prefix.clone(),
                digits: numbering.digits,
            },
        };
        rule.validate().ok()?;
        let selected = saved(&self.settings).contains(&rule);
        Some(self.recipe_save_button("save-numbering", Some(rule), selected, cx))
    }

    fn recipe_save_button(
        &self,
        id: &'static str,
        rule: Option<Recipe>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let disabled = self.settings_edit_in_progress()
            || self.dialog_busy
            || self.ai_settings.organizer.editing.is_some()
            || rule.is_none();
        probe(
            id,
            MaterialButton::new(id)
                .variant(if selected {
                    ButtonVariant::Tonal
                } else {
                    ButtonVariant::Text
                })
                .button_size(ButtonSize::Small)
                .disabled(disabled)
                .labeled(if selected {
                    self.t("取消收藏", "Unsave")
                } else {
                    self.t("收藏规则", "Save rule")
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(rule) = &rule {
                        this.toggle_recipe(rule, cx);
                    }
                })),
        )
        .into_any_element()
    }

    fn recipe_examples(&self, examples: [&'static str; 3], cx: &mut Context<Self>) -> Div {
        row()
            .flex_wrap()
            .gap_1()
            .children(examples.into_iter().enumerate().map(|(i, example)| {
                let id = ("recipe-example", i);
                probe(
                    id,
                    MaterialButton::new(id)
                        .variant(ButtonVariant::Tonal)
                        .button_size(ButtonSize::Small)
                        .labeled(example.to_owned())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.load_recipe(example, window, cx)
                        })),
                )
            }))
    }

    fn recipe_summary(&self, rule: &Recipe, count: usize) -> Div {
        let target = match &rule.action {
            Action::ByMonth {} => self.t("按修改月份整理", "Group by month modified"),
            Action::ByType {} => self.t("按类型整理", "By type"),
            Action::MoveTo { folder } => self
                .t("移到「{folder}」", "Move to “{folder}”")
                .replace("{folder}", folder),
            Action::Number { prefix, digits } => {
                let first = format!("{prefix}{:0width$}", 1, width = *digits as usize);
                self.t("从 {name} 开始编号", "Number from {name}")
                    .replace("{name}", &first)
            }
        };
        row()
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(ColorRole::PRIMARY))
                    .child(
                        self.t("匹配 {count} 个文件", "Matching files: {count}")
                            .replace("{count}", &count.to_string()),
                    ),
            )
            .child(
                icon("arrow_forward")
                    .size(px(16.))
                    .color(color(ColorRole::ON_SURFACE_VARIANT)),
            )
            .child(muted().flex_1().min_w_0().truncate().child(target))
    }

    pub(super) fn recipe_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.recipe_scope_current() {
            return muted()
                .child(self.t(
                    "请在要整理的本地目录中重新打开智能操作。",
                    "Reopen Smart Actions in the local folder you want to organize.",
                ))
                .into_any_element();
        }
        let state = &self.ai_settings.organizer;
        let entries = saved(&self.settings);
        let rule = self.input_recipe(cx);
        let selected = rule.as_ref().is_some_and(|r| entries.contains(r));
        let saving = self.settings_edit_in_progress();
        let disabled = self.dialog_busy || state.editing.is_some();
        let zh = self.language == Language::Chinese;
        let sample = if zh {
            "把图片按修改月份整理"
        } else {
            "Organize images by month"
        };
        let field = TextField::new("organize-rule", &self.form["organize-rule"])
            .label(self.t("用一句话整理文件", "Describe a local rule"))
            .placeholder(sample)
            .outlined()
            .density(TextFieldDensity::Compact)
            .disabled(state.editing.is_some())
            .w_full();
        let mut editor = div().min_w_0().flex().flex_col().gap_2().child(
            row()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(probe("organize-rule", field)),
                )
                .when(!state.recipes_open, |bar| {
                    bar.child(self.recipe_save_button("recipe-save", rule.clone(), selected, cx))
                })
                .when(!entries.is_empty(), |bar| {
                    bar.child(probe(
                        "recipe-library",
                        MaterialButton::new("recipe-library")
                            .variant(ButtonVariant::Tonal)
                            .button_size(ButtonSize::Small)
                            .disabled(disabled)
                            .labeled(if state.recipes_open {
                                self.t("收起", "Close")
                            } else {
                                format!("{} · {}", self.t("已存规则", "Saved"), entries.len())
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                let state = &mut this.ai_settings.organizer;
                                state.recipes_open = !state.recipes_open;
                                cx.notify();
                            })),
                    ))
                }),
        );
        if state.recipes_open {
            let mut list = div()
                .id("recipe-list")
                .flex()
                .flex_col()
                .max_h(px(192.))
                .overflow_y_scroll()
                .gap_1();
            for (i, rule) in entries.into_iter().enumerate() {
                let text = grammar::describe(&rule, zh)
                    .filter(|s| grammar::parse(s).as_ref() == Some(&rule));
                let label = text.clone().unwrap_or_else(|| {
                    self.t("此版本无法读取这条规则", "Rule unavailable in this version")
                });
                let id = ("recipe-load", i);
                let remove = ("recipe-remove", i);
                list = list.child(
                    row()
                        .flex_shrink_0()
                        .child(
                            div().min_w_0().flex_1().child(probe(
                                id,
                                MaterialButton::new(id)
                                    .w_full()
                                    .justify_start()
                                    .variant(ButtonVariant::Text)
                                    .disabled(text.is_none())
                                    .aria_label(label.clone())
                                    .child(div().min_w_0().truncate().child(label))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if let Some(s) = &text {
                                            this.load_recipe(s, window, cx);
                                        }
                                    })),
                            )),
                        )
                        .child(probe(
                            remove,
                            IconButton::new(
                                remove,
                                icon("close"),
                                self.t("从已存规则移除", "Remove saved rule"),
                            )
                            .button_size(ButtonSize::Small)
                            .disabled(saving)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.toggle_recipe(&rule, cx)),
                            ),
                        )),
                );
            }
            let help = self.t(
                "选择规则只会填入条件。预览使用本次范围，不会沿用上次的文件。",
                "A saved rule fills the field. Preview uses the current scope, never previous files.",
            );
            editor = editor.child(list).child(muted().child(help));
        } else if self.ai_plan.is_none() && !self.dialog_busy {
            if let Some(rule) = rule {
                let help = self.t(
                    "只收藏条件与动作。文件夹、链接和点开头的文件保持原位。",
                    "Only the rule is saved. Folders, links and dotfiles stay in place.",
                );
                editor = editor
                    .when_some(state.recipe_hit_count, |d, count| {
                        d.child(self.recipe_summary(&rule, count))
                    })
                    .child(muted().child(help));
            } else {
                let examples = if zh {
                    [sample, "把 PDF 移到「报销」", "把图片重命名为 旅行_001"]
                } else {
                    [sample, "Move PDF to Receipts", "Rename images to Trip_001"]
                };
                let help = if self.input("organize-rule", cx).trim().is_empty() {
                    self.t(
                        "可加类型、修改时间、大小或文件名条件。只处理本层普通文件，不联网。",
                        "Filter by type, modification date, size or name. Local files in this folder only; no network.",
                    )
                } else {
                    self.t(
                        "没有完整识别这条规则。可点一个示例修改，或用引号标出名称。",
                        "Could not interpret the whole rule. Edit an example or quote the name.",
                    )
                };
                editor = editor
                    .child(self.recipe_examples(examples, cx))
                    .child(muted().child(help));
            }
        }
        editor.into_any_element()
    }
}
