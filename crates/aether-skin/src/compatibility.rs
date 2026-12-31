//! 旧数据只投影为通用节点，不保留另一套窗口绘制器或可写业务状态。
use crate::{Region, Shell, Skin, Slot, ui::Ui};
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    pub tab_rows: usize,
    pub vertical: bool,
    pub sidebar: bool,
    pub preview: Option<f32>,
    pub dark: bool,
}
fn slot(name: &str) -> Value {
    json!({"type":"slot","name":name})
}
fn button(action: &str) -> Value {
    json!({"type":"button","action":action})
}
fn element(axis: &str, style: Value, children: Vec<Value>) -> Value {
    json!({"type":"element","layout":axis,"style":style,"children":children})
}
fn named(id: &str, mut node: Value) -> Value {
    node["id"] = json!(id);
    node
}
fn when(condition: &str, yes: Value) -> Value {
    json!({"type":"switch","when":condition,"yes":yes})
}
fn fill(children: Vec<Value>) -> Value {
    element("column", json!({"grow":1,"overflow":"hidden"}), children)
}
fn artwork(width: f32, height: f32) -> Value {
    element(
        "column",
        json!({"width":width.round() as u16,"height":height.round() as u16,"shrink":false,"overflow":"hidden"}),
        vec![slot("artwork")],
    )
}
fn brand() -> Value {
    let mut node = named(
        "window-drag-handle",
        element(
            "row",
            json!({"height":64,"width":"fill","paddingLeft":88,"gap":4,"align":"center","shrink":false}),
            vec![
                slot("windowControls"),
                element(
                    "column",
                    json!({"fontFamily":"Georgia","fontWeight":700}),
                    vec![json!({"type":"label","text":"Aether","size":26})],
                ),
                slot("tabMenu"),
            ],
        ),
    );
    node["dragWindow"] = json!(true);
    node
}
fn artwork_ink(skin: &Skin, viewport: Viewport) -> String {
    (if viewport.dark {
        &skin.dark
    } else {
        &skin.light
    })
    .as_ref()
    .and_then(|p| p.navigation.as_ref())
    .map_or_else(|| "$navigationText".into(), |p| p.ink.clone())
}
fn legacy_header(skin: &Skin, viewport: Viewport, height: f32, extra: Vec<Value>) -> Value {
    let mut children = Vec::new();
    if skin.banner.is_some() {
        let mut art = artwork(650., height);
        art["style"]["absolute"] = json!(true);
        art["style"]["right"] = json!(0);
        children.push(art);
    }
    children.push(element(
        "column",
        json!({"width":248,"shrink":false}),
        vec![brand()],
    ));
    children.extend(extra);
    named(
        "skin-header",
        element(
            "row",
            json!({"height":height.round() as u16,"align":"center","background":"$navigation","foreground":if skin.banner.is_some(){artwork_ink(skin,viewport)}else{"$navigationText".into()},"shrink":false,"overflow":"hidden"}),
            children,
        ),
    )
}
fn preview(skin: &Skin, viewport: Viewport) -> Value {
    let width = viewport.preview.unwrap_or(336.) + 2. * f32::from(skin.geometry.preview_inset);
    when(
        "previewVisible",
        element(
            "column",
            json!({"width":width as u16,"shrink":false}),
            vec![slot("preview")],
        ),
    )
}
fn workspace(skin: &Skin, viewport: Viewport, sidebar: bool) -> Value {
    let files = if sidebar {
        fill(vec![slot("files"), slot("status")])
    } else {
        slot("files")
    };
    let body = element(
        "row",
        json!({"grow":1}),
        vec![files, preview(skin, viewport)],
    );
    let mut children = vec![slot("glass"), slot("toolbar"), body];
    if !sidebar {
        children.push(slot("status"));
    }
    named(
        "skin-workspace",
        element(
            "column",
            json!({"grow":1,"radius":if skin.layout.shell == Shell::Classic {skin.geometry.panel_radius} else {0},"background":"$panel","overflow":"hidden"}),
            children,
        ),
    )
}
fn classic(skin: &Skin, viewport: Viewport) -> Value {
    let mut grip = named(
        "window-drag-handle",
        element(
            "row",
            json!({"width":146,"height":"fill","gap":8,"align":"center","shrink":false}),
            vec![
                slot("logo"),
                json!({"type":"label","text":"Aether","size":17}),
            ],
        ),
    );
    grip["dragWindow"] = json!(true);
    let header = element(
        "row",
        json!({"height":48,"paddingLeft":86,"paddingRight":12,"gap":8,"align":"center","shrink":false}),
        vec![
            slot("windowControls"),
            grip,
            slot("tabs"),
            slot("tabMenu"),
            button("tabLayout"),
            button("sidebar"),
        ],
    );
    let mut navigation = Vec::new();
    for source in skin.layout.navigation {
        let node = match source {
            Slot::Tabs => when(
                "verticalTabs",
                if skin.layout.stack && viewport.sidebar {
                    element(
                        "column",
                        json!({"height":(100. + viewport.tab_rows as f32 * 44.).clamp(144.,(viewport.height*0.4).clamp(144.,280.)) as u16,"shrink":false}),
                        vec![slot("verticalTabs")],
                    )
                } else {
                    slot("verticalTabs")
                },
            ),
            Slot::Sidebar => when("sidebarVisible", slot("sidebar")),
        };
        navigation.push(node);
    }
    if skin.layout.stack && viewport.sidebar {
        if skin.banner.is_some() && viewport.height >= 640. {
            navigation.insert(
                0,
                artwork(
                    skin.geometry.sidebar_width.into(),
                    f32::from(skin.geometry.sidebar_width) * 92. / 260.,
                ),
            );
        }
        navigation = vec![element(
            "column",
            json!({"width":skin.geometry.sidebar_width,"radius":skin.geometry.panel_radius,"background":"$navigation","overflow":"hidden","shrink":false}),
            navigation,
        )];
    } else if skin.banner.is_some() && viewport.height >= 640. {
        for node in &mut navigation {
            if node["when"] == "sidebarVisible" {
                node["yes"] = element(
                    "column",
                    json!({"width":skin.geometry.sidebar_width,"shrink":false}),
                    vec![
                        artwork(
                            skin.geometry.sidebar_width.into(),
                            f32::from(skin.geometry.sidebar_width) * 92. / 260.,
                        ),
                        slot("sidebar"),
                    ],
                );
            }
        }
    }
    navigation.push(workspace(skin, viewport, false));
    fill(vec![
        header,
        element(
            "row",
            json!({"grow":1,"paddingLeft":skin.geometry.gap,"paddingRight":skin.geometry.gap,"paddingBottom":skin.geometry.gap,"gap":skin.geometry.gap}),
            navigation,
        ),
    ])
}
fn docked(skin: &Skin, viewport: Viewport) -> Value {
    let regions = skin
        .layout
        .composition
        .expect("legacy composition")
        .at_width(viewport.width);
    let side_tabs = regions
        .iter()
        .any(|r| matches!(r,Region::Tabs(e) if e.side()));
    let reserve = 340.
        + if side_tabs {
            f32::from(skin.geometry.sidebar_width)
        } else {
            0.
        };
    let preview_width = viewport
        .preview
        .map(|width| width + 2. * f32::from(skin.geometry.preview_inset))
        .filter(|width| viewport.width >= reserve + width);
    let sidebar = viewport.sidebar
        && viewport.width
            >= reserve + preview_width.unwrap_or_default() + f32::from(skin.geometry.sidebar_width);
    let mut body = named("dock-files", fill(vec![slot("glass"), slot("files")]));
    for region in regions.into_iter().rev() {
        let (id, part) = match region {
            Region::Tabs(edge) if edge.side() => ("dock-tabs", slot("verticalTabs")),
            Region::Tabs(_) => (
                "dock-tabs",
                element(
                    "row",
                    json!({"height":44,"paddingLeft":12,"paddingRight":12,"background":"$navigation","align":"center","shrink":false}),
                    vec![slot("tabs")],
                ),
            ),
            Region::Sidebar(_) if sidebar => ("dock-sidebar", slot("sidebar")),
            Region::Preview(_) if preview_width.is_some() => {
                ("dock-preview", preview(skin, viewport))
            }
            Region::Toolbar(_) => ("dock-toolbar", slot("toolbar")),
            Region::Status(_) => ("dock-status", slot("status")),
            _ => continue,
        };
        let style = if matches!(region,Region::Tabs(e) if e.side())
            || matches!(region, Region::Sidebar(_))
        {
            json!({"width":skin.geometry.sidebar_width,"shrink":false})
        } else {
            json!({"shrink":false})
        };
        let part = named(id, element("column", style, vec![part]));
        let edge = region.edge();
        let pair = if edge.leading() {
            vec![part, body]
        } else {
            vec![body, part]
        };
        body = element(
            if edge.side() { "row" } else { "column" },
            json!({"grow":1,"overflow":"hidden"}),
            pair,
        );
    }
    fill(vec![
        legacy_header(
            skin,
            viewport,
            64.,
            vec![button("sidebar"), button("settings")],
        ),
        body,
    ])
}

impl Skin {
    /// 在能展开全部停靠区的宽度上枚举稳定 ID。只取样式，不把示例尺寸写回皮肤。
    pub fn layout_elements(&self) -> std::collections::BTreeMap<String, crate::canvas::Style> {
        let mut elements = std::collections::BTreeMap::new();
        if self.ui.is_none() {
            let mut ui = self.project_layout(Viewport {
                width: 2560.,
                height: 900.,
                tab_rows: 1,
                vertical: true,
                sidebar: true,
                preview: Some(336.),
                dark: false,
            });
            ui.visit_elements_mut(|_, e| {
                if let Some(id) = &e.id {
                    elements.insert(id.clone(), e.style.clone());
                }
            });
        }
        elements
    }

    pub fn resolved_ui(&self, viewport: Viewport) -> Ui {
        if let Some(ui) = &self.ui {
            if ui.canvas {
                return ui.as_ref().clone();
            }
            let mut projected = ui.as_ref().clone();
            let project = |tree: &mut crate::ui::TreeLayout| {
                let extra = tree
                    .header
                    .take()
                    .map(|header| {
                        serde_json::to_value(crate::ui::Node::Row(header)).expect("legacy header")
                    })
                    .into_iter()
                    .chain(std::iter::once(button("settings")))
                    .collect();
                let body = serde_json::to_value(&tree.body).expect("legacy body");
                tree.body = serde_json::from_value(fill(vec![
                    legacy_header(self, viewport, 64., extra),
                    body,
                ]))
                .expect("legacy tree projection");
            };
            project(&mut projected.wide);
            if let Some(compact) = &mut projected.compact {
                project(&mut compact.layout);
            }
            projected.canvas = true;
            return projected;
        }
        let mut ui = self.project_layout(viewport);
        if !self.layout_styles.is_empty() {
            ui.visit_elements_mut(|_, e| {
                if let Some(style) = e.id.as_ref().and_then(|id| self.layout_styles.get(id)) {
                    style.apply(&mut e.style);
                }
            });
        }
        ui
    }

    fn project_layout(&self, viewport: Viewport) -> Ui {
        let body = if self.layout.composition.is_some() {
            docked(self, viewport)
        } else {
            match self.layout.shell {
                Shell::Classic => classic(self, viewport),
                Shell::Sidebar | Shell::Workset => {
                    let width = f32::from(self.geometry.sidebar_width);
                    let art = self.banner.is_some() && viewport.height >= 640.;
                    let height = if art && self.layout.shell == Shell::Workset {
                        width * 237. / 280.
                    } else if art {
                        64. + width * 0.43
                    } else {
                        64.
                    };
                    let mut header = vec![];
                    if art {
                        let mut image = artwork(width, height);
                        image["style"]["absolute"] = json!(true);
                        image["style"]["top"] = json!(0);
                        header.push(image);
                    }
                    header.push(brand());
                    let tabs_height = (60. + viewport.tab_rows as f32 * 44.)
                        .clamp(112., (viewport.height * 0.34).clamp(112., 264.));
                    let side = named(
                        "skin-sidebar",
                        element(
                            "column",
                            json!({"width":self.geometry.sidebar_width,"height":"fill","background":"$navigation","foreground":"$navigationText","overflow":"hidden","shrink":false}),
                            vec![
                                element(
                                    "stack",
                                    json!({"height":height as u16,"shrink":false,"foreground":if art {artwork_ink(self,viewport)}else{"$navigationText".into()}}),
                                    header,
                                ),
                                element(
                                    "column",
                                    json!({"height":tabs_height as u16,"paddingTop":8,"paddingBottom":8,"shrink":false}),
                                    vec![slot("verticalTabs")],
                                ),
                                slot("sidebarNavigation"),
                                slot("sidebarFooter"),
                            ],
                        ),
                    );
                    element(
                        "row",
                        json!({"width":"fill","height":"fill"}),
                        vec![side, workspace(self, viewport, true)],
                    )
                }
                Shell::Panorama | Shell::Transfer => {
                    let panorama = self.layout.shell == Shell::Panorama;
                    let height = if panorama && viewport.height >= 700. {
                        82.
                    } else {
                        64.
                    };
                    let header = legacy_header(
                        self,
                        viewport,
                        height,
                        if panorama {
                            vec![slot("navigationShortcuts")]
                        } else {
                            vec![]
                        },
                    );
                    let tabs = named(
                        "skin-tabs",
                        element(
                            "row",
                            json!({"height":42,"paddingLeft":12,"paddingRight":12,"shrink":false,"align":"center","background":"$block"}),
                            vec![slot("tabs")],
                        ),
                    );
                    let mut body = Vec::new();
                    if !panorama {
                        body.push(named(
                            "transfer-navigation",
                            element(
                                "column",
                                json!({"width":70,"height":"fill","shrink":false}),
                                vec![slot("navigationShortcuts")],
                            ),
                        ));
                    }
                    body.push(when("sidebarDrawer",named("scene-drawer",element("column",json!({"width":self.geometry.sidebar_width,"shrink":false,"background":"$navigation","foreground":"$navigationText"}),vec![slot("sidebarNavigation")]))));
                    body.push(workspace(self, viewport, false));
                    fill(vec![header, tabs, element("row", json!({"grow":1}), body)])
                }
            }
        };
        serde_json::from_value(json!({"canvas":true,"wide":{"body":body}}))
            .expect("legacy skin projection")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_materials_preserve_dynamic_geometry_and_reject_invalid_overrides() {
        use crate::canvas::{Length, Material};
        let mut skin =
            crate::SkinPackage::parse(include_bytes!("../../../plugins/skins/mulan.json"))
                .unwrap()
                .contributes
                .skin;
        let mut viewport = Viewport {
            width: 1200.,
            height: 800.,
            tab_rows: 1,
            vertical: true,
            sidebar: true,
            preview: None,
            dark: false,
        };
        for width in [220, 296] {
            skin.geometry.sidebar_width = width;
            viewport.height = if width == 220 { 600. } else { 820. };
            let mut ui = skin.resolved_ui(viewport);
            let mut seen = 0;
            ui.visit_elements_mut(|_, e| match e.id.as_deref() {
                Some("skin-sidebar") => {
                    assert_eq!(e.style.width, Some(Length::Dp(width)));
                    assert_eq!(e.style.material, Some(Material::Glass));
                    seen += 1;
                }
                Some("skin-workspace") => {
                    assert_eq!(e.style.material, Some(Material::Surface));
                    seen += 1;
                }
                _ => {}
            });
            assert_eq!(seen, 2);
        }
        let mut doc = serde_json::to_value(&skin).unwrap();
        for bad in [
            json!({"unknown":{}}),
            json!({"skin-sidebar":{"radius":129}}),
            json!({"skin-workspace":{"background":"red"}}),
            json!({"skin-workspace":{"width":100}}),
        ] {
            doc["layoutStyles"] = bad;
            assert!(
                serde_json::from_value::<Skin>(doc.clone()).map_or(true, |s| s.validate().is_err())
            );
        }
        skin.ui = Some(Box::new(skin.resolved_ui(viewport)));
        assert!(skin.validate().is_err());
    }

    #[test]
    fn docked_preview_releases_the_sidebar_only_while_space_is_tight() {
        let skin = crate::SkinPackage::parse(include_bytes!("../../../examples/skins/tide.json"))
            .unwrap()
            .contributes
            .skin;
        let viewport = Viewport {
            width: 900.,
            height: 600.,
            tab_rows: 1,
            vertical: false,
            sidebar: true,
            preview: Some(336.),
            dark: false,
        };
        for (width, show) in [(900., false), (1280., true)] {
            let mut ui = skin.resolved_ui(Viewport { width, ..viewport });
            let mut ids = Vec::new();
            ui.visit_elements_mut(|_, e| {
                if let Some(id) = &e.id {
                    ids.push(id.clone())
                }
            });
            assert!(ids.iter().any(|id| id == "dock-preview"));
            assert_eq!(ids.iter().any(|id| id == "dock-sidebar"), show);
        }
    }

    #[test]
    fn every_legacy_layout_resolves_to_serializable_canvas_nodes() {
        for source in [
            include_bytes!("../../../plugins/skins/mulan.json").as_slice(),
            include_bytes!("../../../plugins/skins/qingyu.json"),
            include_bytes!("../../../plugins/skins/yehang.json"),
            include_bytes!("../../../plugins/skins/zhuxu.json"),
            include_bytes!("../../../examples/skins/tide.json"),
            include_bytes!("../../../examples/skins/inkstone.json"),
        ] {
            let package = crate::SkinPackage::parse(source).unwrap();
            for width in [800., 1280.] {
                let ui = package.contributes.skin.resolved_ui(Viewport {
                    width,
                    height: 800.,
                    tab_rows: 3,
                    vertical: true,
                    sidebar: true,
                    preview: Some(336.),
                    dark: false,
                });
                assert!(ui.canvas);
                assert_eq!(
                    serde_json::from_slice::<Ui>(&serde_json::to_vec(&ui).unwrap()).unwrap(),
                    ui
                );
            }
        }
    }
}
