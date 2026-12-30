//! 权限提示属于出错的窗格。按它的内容区大小折叠说明，始终保留恢复动作。
use super::*;
use crate::ui_test::probe;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
enum Density {
    Full,
    Compact,
    Icons,
}

impl Density {
    fn button(
        self,
        id: (&'static str, usize),
        symbol: &'static str,
        label: String,
        variant: ButtonVariant,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        if self == Self::Icons {
            return probe(
                id,
                IconButton::new(id, icon(symbol), label)
                    .when(variant == ButtonVariant::Tonal, |b| {
                        b.variant(IconButtonVariant::Tonal)
                    })
                    .button_size(ButtonSize::ExtraSmall)
                    // 四行布局只剩约 46 点，不能让默认 48 点的命中区伸到分隔线上。
                    .max_h(px(40.))
                    .min_w_0()
                    .w(px(28.))
                    .on_click(on_click),
            );
        }
        probe(
            id,
            MaterialButton::new(id)
                .variant(variant)
                .accessibility_label(label.clone())
                .when(self == Self::Compact, |b| {
                    b.button_size(ButtonSize::ExtraSmall).max_h(px(40.))
                })
                .when(self == Self::Full && !symbol.is_empty(), |b| {
                    b.icon(icon(symbol))
                })
                .child(label)
                .on_click(on_click),
        )
    }
}

impl Explorer {
    pub(super) fn render_file_access_help(
        &self,
        pane_index: usize,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let bounds = self.pointer.panes.borrow().get(&pane_index).copied();
        let density = match bounds {
            Some(b) if b.size.width < theme::text_size(300.) => Density::Icons,
            Some(b)
                if b.size.width < theme::text_size(510.)
                    || b.size.height < theme::text_size(410.) =>
            {
                Density::Compact
            }
            None if self.tab().visible_browsers().len() > 1 => Density::Compact,
            _ => Density::Full,
        };
        let compact = density != Density::Full;
        let short = bounds.is_some_and(|b| b.size.height < theme::text_size(76.));
        let title = if density == Density::Icons || short {
            self.t("访问受限", "Access denied")
        } else {
            self.t("需要访问这个文件夹", "Folder access is needed")
        };
        let choose = path.clone();
        let choose = density.button(
            ("access-choose-directory", pane_index),
            "folder_open",
            self.t("选择文件夹…", "Choose folder…"),
            ButtonVariant::Tonal,
            cx.listener(move |this, _, window, cx| {
                this.activate_file_pane(pane_index, window, cx);
                this.choose_file_access_directory(Some(choose.clone()), window, cx);
            }),
        );
        let retry = density.button(
            ("access-retry", pane_index),
            "refresh",
            self.t("重新检查", "Check again"),
            ButtonVariant::Text,
            cx.listener(move |this, _, window, cx| {
                this.activate_file_pane(pane_index, window, cx);
                // 重试只重读这一栏。系统权限诊断由用户从设置明确打开。
                this.focus.focus(window, cx);
                this.load_pane(pane_index, cx);
            }),
        );
        let help = (!cfg!(windows)).then(|| {
            let path = path.clone();
            let (density, symbol, label) = if compact {
                (
                    Density::Icons,
                    "settings",
                    self.t("权限与诊断", "Privacy & diagnostics"),
                )
            } else {
                (
                    Density::Full,
                    "",
                    self.t(
                        "仍然受阻？查看完整磁盘访问",
                        "Still blocked? Review Full Disk Access",
                    ),
                )
            };
            density.button(
                ("access-more-help", pane_index),
                symbol,
                label,
                ButtonVariant::Text,
                cx.listener(move |this, _, window, cx| {
                    this.activate_file_pane(pane_index, window, cx);
                    this.page = crate::state::Page::Settings;
                    this.settings_section = 5;
                    this.workspace_focus.focus(window, cx);
                    this.check_file_access(Some(path.clone()), cx);
                }),
            )
        });
        let id = ("file-access-help", pane_index);
        let panel = div()
            .id(id)
            .role(accesskit::Role::Group)
            .aria_label(format!("{title} · {}", path.display()))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .items_center()
            .justify_center()
            .gap_3()
            .p_8()
            .when(compact, |d| d.p_1().gap_1())
            .when(!compact, |d| {
                d.child(
                    icon("folder_off")
                        .size(px(40.))
                        .color(color(ColorRole::ON_SURFACE_VARIANT)),
                )
            })
            .when(
                !short || bounds.is_some_and(|b| b.size.width >= theme::text_size(450.)),
                |d| {
                    let detail = path.display().to_string();
                    d.when(short, |d| d.flex_row().gap_3()).child(
                        div()
                            .id(("access-title", pane_index))
                            .max_w_full()
                            .truncate()
                            .text_size(theme::text_size(if compact { 15. } else { 22. }))
                            .font_weight(theme::font_weight(FontWeight::MEDIUM))
                            .when(compact, |d| {
                                d.tooltip(move |window, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new(detail.clone())
                                        .build(window, cx)
                                })
                            })
                            .child(title),
                    )
                },
            );
        if compact {
            return probe(
                id,
                panel.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .child(choose)
                        .child(retry)
                        .children(help),
                ),
            );
        }
        let settings = path.clone();
        probe(id, panel
            .child(div().max_w(px(460.)).truncate().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(path.display().to_string()))
            .child(div().max_w(px(460.)).text_center().text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(if cfg!(windows) {
                    self.t("确认当前 Windows 帐户有权访问此文件夹。", "Check that the current Windows account can access this folder.")
                } else {
                    self.t("先通过系统选择框选中此文件夹。若仍无法访问，可检查“文件与文件夹”权限。", "Choose this folder in the system picker first. If access is still blocked, review Files and Folders permissions.")
                }))
            .child(div().flex().flex_wrap().justify_center().gap_2().child(choose)
                .when(!cfg!(windows), |buttons| buttons.child(density.button(
                    ("access-files-settings", pane_index), "settings",
                    self.t("文件与文件夹权限", "Files and Folders"), ButtonVariant::Outlined,
                    cx.listener(move |this, _, window, cx| {
                        this.activate_file_pane(pane_index, window, cx);
                        this.focus.focus(window, cx);
                        this.open_file_access_settings(Some(settings.clone()), false, cx);
                    })))))
            .child(retry).children(help))
    }
}
