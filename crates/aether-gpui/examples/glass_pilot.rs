//! cargo run -p aether-gpui --example glass_pilot --features glass-pilot,visual-test
#[cfg(target_os = "macos")]
mod mac {
    use aether_gpui::{glass_pilot::underlay, views::icon};
    use gpui_kit::{prelude::*, *};
    use std::time::Instant;

    pub struct Pilot {
        dark: bool,
        moving: bool,
        scene: usize,
        selected: [usize; 3],
        focus: FocusHandle,
        start: Instant,
        reduced: bool,
    }

    impl Pilot {
        fn group(&self, column: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
            let ink = if self.dark {
                rgb(0xf4f7f9)
            } else {
                rgb(0x173331)
            };
            let mut group = div()
                .id(("pilot-group", column))
                .relative()
                .flex()
                .w(px(204.))
                .h(px(64.))
                .p(px(6.))
                .rounded_full()
                .items_center()
                .shadow(vec![
                    BoxShadow::new(px(0.), px(4.), rgba(0x10202424).into()).blur_radius(px(12.)),
                ]);
            if column == 0 || self.reduced {
                group = group
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(
                            if self.dark {
                                rgba(0x404c4de0)
                            } else {
                                rgba(0xf5faf5d6)
                            },
                            0.,
                        ),
                        linear_color_stop(
                            if self.dark {
                                rgba(0x243131c2)
                            } else {
                                rgba(0xd8e7ded1)
                            },
                            1.,
                        ),
                    ))
                    .border_1()
                    .border_color(rgba(0xffffff70));
            } else {
                group = group.child(underlay(
                    if column == 1 {
                        "pilot-frosted"
                    } else {
                        "pilot-refractive"
                    },
                    column == 2,
                    self.dark,
                    window,
                    cx,
                ));
            }
            group = group.child(
                div()
                    .absolute()
                    .top(px(6.))
                    .left(px(6. + self.selected[column] as f32 * 64.))
                    .w(px(64.))
                    .h(px(52.))
                    .rounded_full()
                    .bg(if column == 0 {
                        if self.dark {
                            rgba(0x566364ff)
                        } else {
                            rgba(0xffffffff)
                        }
                    } else if self.dark {
                        rgba(0xffffff20)
                    } else {
                        rgba(0xffffff48)
                    }),
            );
            for (index, symbol) in ["view_list", "grid_view", "view_column"]
                .into_iter()
                .enumerate()
            {
                group = group.child(
                    div()
                        .id(("pilot-option", column * 3 + index))
                        .map(|button| {
                            #[cfg(feature = "visual-test")]
                            let button = button.test_support();
                            button
                        })
                        .relative()
                        .flex()
                        .w(px(64.))
                        .h(px(52.))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(ink.opacity(0.08)))
                        .active(|s| s.bg(ink.opacity(0.16)))
                        .child(icon(symbol).size(px(26.)).color(ink))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.selected[column] = index;
                            this.focus.focus(window, cx);
                            cx.notify();
                        })),
                );
            }
            group.into_any_element()
        }

        fn background(&self, column: usize) -> AnyElement {
            let scene = self.scene;
            let dark = self.dark;
            let phase = if self.moving {
                self.start.elapsed().as_secs_f32() * 28. % 32.
            } else {
                0.
            };
            let base = if dark { rgb(0x183431) } else { rgb(0xc5e5da) };
            let mut background = div()
                .relative()
                .w(px(272.))
                .h(px(264.))
                .bg(linear_gradient(
                    125.,
                    linear_color_stop(base, 0.),
                    linear_color_stop(if dark { rgb(0x4e3552) } else { rgb(0xf2c59e) }, 1.),
                ))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                                for row in 0..9 {
                                    for x in 0..10 {
                                        let left = bounds.left() + px(x as f32 * 32. - 32. + phase);
                                        let top = bounds.top() + px(row as f32 * 32.);
                                        let color = if scene == 0 {
                                            if (x + row) % 2 == 0 {
                                                rgba(0xffffff50)
                                            } else {
                                                rgba(0x16483f38)
                                            }
                                        } else if scene == 1 {
                                            rgba(0x16483f9a)
                                        } else {
                                            [rgba(0x368c9ca0), rgba(0xf99b7290), rgba(0x9172c590)]
                                                [x % 3]
                                        };
                                        let width = if scene == 1 { 2. } else { 32. };
                                        window.paint_quad(fill(
                                            Bounds::new(point(left, top), size(px(width), px(32.))),
                                            color,
                                        ));
                                    }
                                }
                            });
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            for row in 0..4 {
                background = background.child(
                    div()
                        .absolute()
                        .top(px(22. + row as f32 * 62.))
                        .left(px(12. + phase))
                        .text_size(px(17.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if dark {
                            rgba(0xffffff94)
                        } else {
                            rgba(0x143f3599)
                        })
                        .child(if row % 2 == 0 {
                            "Aether  ·  0123456789"
                        } else {
                            "细线 / 文字 / 色彩"
                        }),
                );
            }
            background
                .id(("pilot-background", column))
                .into_any_element()
        }
    }

    impl Render for Pilot {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.moving && !self.reduced {
                let this = cx.entity().downgrade();
                window.on_next_frame(move |_, cx| {
                    let _ = this.update(cx, |_, cx| cx.notify());
                });
            }
            let ink = if self.dark {
                rgb(0xe6eeeb)
            } else {
                rgb(0x193c33)
            };
            let mut controls = div().flex().items_center().gap_2();
            for (index, label) in ["棋盘格", "细线与文字", "彩色背景"].into_iter().enumerate()
            {
                controls = controls.child(
                    div()
                        .id(("pilot-scene", index))
                        .px_3()
                        .py_2()
                        .rounded_full()
                        .cursor_pointer()
                        .bg(ink.opacity(if self.scene == index { 0.13 } else { 0.05 }))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.scene = index;
                            cx.notify();
                        })),
                );
            }
            controls = controls
                .child(div().flex_1())
                .child(
                    div()
                        .id("pilot-motion")
                        .px_3()
                        .py_2()
                        .rounded_full()
                        .cursor_pointer()
                        .bg(ink.opacity(0.08))
                        .child(if self.moving {
                            "暂停背景"
                        } else {
                            "移动背景"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.moving = !this.moving;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id("pilot-dark")
                        .px_3()
                        .py_2()
                        .rounded_full()
                        .cursor_pointer()
                        .bg(ink.opacity(0.08))
                        .child(if self.dark { "浅色" } else { "深色" })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dark = !this.dark;
                            cx.notify();
                        })),
                );
            let mut samples = div().flex().gap(px(16.));
            for (column, (title, detail)) in [
                ("原底板", "渐层与高光"),
                ("磨砂玻璃", "背景模糊"),
                ("折射玻璃", "背景弯折与边缘厚度"),
            ]
            .into_iter()
            .enumerate()
            {
                let group = self.group(column, window, cx);
                samples = samples.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .w(px(272.))
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .relative()
                                .h(px(264.))
                                .child(self.background(column))
                                .child(div().absolute().top(px(100.)).left(px(34.)).child(group)),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(ink.opacity(0.68))
                                .child(detail),
                        ),
                );
            }
            div()
                .id("glass-pilot-root")
                .track_focus(&self.focus)
                .size_full()
                .flex()
                .flex_col()
                .p(px(32.))
                .gap(px(24.))
                .text_size(px(14.))
                .text_color(ink)
                .bg(if self.dark {
                    rgb(0x101c19)
                } else {
                    rgb(0xf3f6f1)
                })
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    match event.keystroke.key.as_str() {
                        "right" => this
                            .selected
                            .iter_mut()
                            .for_each(|value| *value = (*value + 1) % 3),
                        "left" => this
                            .selected
                            .iter_mut()
                            .for_each(|value| *value = (*value + 2) % 3),
                        _ => return,
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(26.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("玻璃底板"),
                        )
                        .child(
                            div()
                                .pb_1()
                                .text_color(ink.opacity(0.55))
                                .child("局部试点 · Aether Explorer"),
                        ),
                )
                .child(controls)
                .child(samples)
                .child(div().text_size(px(13.)).text_color(ink.opacity(0.6)).child(
                    if self.reduced {
                        "系统已要求减少透明度，当前显示普通底板。"
                    } else {
                        "点击图标切换选中项；方向键切换三组按钮。"
                    },
                ))
        }
    }

    pub fn run() {
        gpui_kit::application()
            .with_assets(gpui_kit_material::icons::Assets::new())
            .run(|cx| {
                gpui_kit::init(cx);
                gpui_kit_material::init(cx);
                aether_gpui::theme::init(0xc7edcc, false, Some(".AppleSystemUIFont".into()), cx);
                let system = aether_platform::appearance::system_appearance().ok();
                let (handle, entity) = gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                            None,
                            size(px(912.), px(660.)),
                            cx,
                        ))),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Aether · 玻璃底板试点".into()),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| {
                            let focus = cx.focus_handle();
                            focus.focus(window, cx);
                            Pilot {
                                dark: false,
                                moving: false,
                                scene: 0,
                                selected: [0; 3],
                                focus,
                                start: Instant::now(),
                                reduced: system
                                    .is_some_and(|s| s.reduce_transparency || s.increase_contrast),
                            }
                        })
                    },
                )
                .expect("open glass pilot");
                #[cfg(feature = "visual-test")]
                if let Some(output) = std::env::args().skip_while(|arg| arg != "--verify").nth(1) {
                    verify(handle, entity, std::path::PathBuf::from(output), cx);
                }
                #[cfg(not(feature = "visual-test"))]
                let _ = (handle, entity);
                cx.activate(true);
            });
    }

    #[cfg(feature = "visual-test")]
    fn verify(
        handle: AnyWindowHandle,
        entity: Entity<Pilot>,
        output: std::path::PathBuf,
        cx: &mut App,
    ) {
        use gpui_kit::test::TestWindowExt as _;
        cx.spawn(async move |cx| {
            let result = async {
                std::fs::create_dir_all(&output)?;
                cx.background_executor().timer(std::time::Duration::from_millis(350)).await;
                handle.update(cx, |_, window, cx| -> anyhow::Result<()> {
                    let reduced = entity.read(cx).reduced;
                    entity.update(cx, |this, cx| { this.reduced = true; cx.notify(); });
                    window.render_frame(cx);
                    window.render_to_image()?.save(output.join("without-glass.png"))?;
                    entity.update(cx, |this, cx| { this.reduced = reduced; cx.notify(); });
                    Ok(())
                })??;
                for (name, scene, dark) in [("checker-light", 0, false), ("lines-light", 1, false), ("colors-light", 2, false), ("colors-dark", 2, true)] {
                    handle.update(cx, |_, window, cx| -> anyhow::Result<()> {
                        entity.update(cx, |this, cx| { this.scene = scene; this.dark = dark; cx.notify(); });
                        window.render_frame(cx);
                        let image = window.render_to_image()?;
                        if name == "checker-light" {
                            let scale = window.scale_factor();
                            let sample = |x: f32, y: f32| image.get_pixel((x * scale) as u32, (y * scale) as u32).0;
                            anyhow::ensure!(sample(72., 210.)[0] > sample(40., 210.)[0] + 30, "checker background lost cell contrast");
                        }
                        image.save(output.join(format!("{name}.png")))?;
                        Ok(())
                    })??;
                }
                handle.update(cx, |_, window, cx| -> anyhow::Result<()> {
                    window.click(("pilot-option", 8usize), cx);
                    anyhow::ensure!(entity.read(cx).selected[2] == 2, "glass underlay blocked pointer input");
                    window.press("left", cx);
                    anyhow::ensure!(entity.read(cx).selected[2] == 1, "glass underlay blocked keyboard input");
                    Ok(())
                })??;
                let started = Instant::now();
                for frame in 0..120 {
                    handle.update(cx, |_, window, cx| {
                        entity.update(cx, |this, cx| { this.start = Instant::now() - std::time::Duration::from_millis(frame * 16); this.moving = true; cx.notify(); });
                        window.render_frame(cx);
                    })?;
                    cx.background_executor().timer(std::time::Duration::from_millis(16)).await;
                }
                handle.update(cx, |_, window, cx| -> anyhow::Result<()> {
                    entity.update(cx, |this, cx| { this.moving = false; cx.notify(); });
                    window.render_frame(cx);
                    window.render_to_image()?.save(output.join("after-motion.png"))?;
                    Ok(())
                })??;
                std::fs::write(output.join("verification.json"), serde_json::to_vec_pretty(&serde_json::json!({
                    "passed": true, "pointer": true, "keyboard": true, "animated_frames": 120,
                    "animation_wall_seconds": started.elapsed().as_secs_f64(),
                    "capture": "same-frame GPUI scene before glass; no desktop capture or CPU pixel processing",
                    "scope": "pilot comparison; not a full-toolbar performance qualification"
                }))?)?;
                Ok::<_, anyhow::Error>(())
            }.await;
            if let Err(error) = &result { eprintln!("Glass pilot verification: {error:#}"); }
            cx.update(|cx| cx.quit());
            result.expect("glass pilot verification");
        }).detach();
    }
}

#[cfg(target_os = "macos")]
fn main() {
    mac::run();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The glass pilot currently requires macOS.");
}
