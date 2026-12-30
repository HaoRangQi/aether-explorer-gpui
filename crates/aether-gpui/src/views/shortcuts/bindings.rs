use super::*;
use aether_core::{
    Settings,
    settings::shortcuts::{SHORTCUTS, normalize},
};
use serde_json::Value;

struct KeymapState {
    toolkit: Vec<KeyBinding>,
    applied: Option<Value>,
}
impl Global for KeymapState {}

pub(super) fn register(cx: &mut App) {
    let toolkit = cx.key_bindings().borrow().bindings().cloned().collect();
    cx.set_global(KeymapState {
        toolkit,
        applied: None,
    });
    apply(&Settings::default(), cx).expect("valid built-in application shortcuts");
}

pub(crate) fn apply(settings: &Settings, cx: &mut App) -> Result<(), crate::i18n::UiError> {
    let Some(state) = cx.try_global::<KeymapState>() else {
        return Ok(());
    };
    let overrides = &settings.values["shortcutOverrides"];
    if state.applied.as_ref() == Some(overrides) {
        return Ok(());
    }
    let mut bindings = state.toolkit.clone();
    for command in SHORTCUTS {
        let context = if command.context.is_empty() {
            None
        } else {
            Some(std::rc::Rc::new(
                KeyBindingContextPredicate::parse(command.context)
                    .map_err(crate::i18n::UiError::from)?,
            ))
        };
        for raw in command.keys(settings) {
            let key = normalize(&raw).map_err(crate::i18n::UiError::from)?;
            // 反向遍历取决于触发的键位，而不是动作处理时窗口上次收到的修饰键状态。
            let action = if command.id == "otherPane" && key == "shift-tab" {
                Box::new(FocusPreviousPane) as Box<dyn Action>
            } else {
                cx.build_action(command.action, None)
                    .map_err(|_| crate::i18n::UiError::from("快捷键配置无效，请恢复默认快捷键。"))?
            };
            bindings.push(
                KeyBinding::load(&key, action, context.clone(), false, None, cx).map_err(|_| {
                    crate::i18n::UiError::from("快捷键配置无效，请恢复默认快捷键。")
                })?,
            );
        }
    }
    bindings.push(KeyBinding::new("escape", Escape, Some("Explorer")));
    bindings.push(KeyBinding::new(
        "tab",
        crate::app::CompletePath,
        Some("AddressBar > Input"),
    ));
    bindings.push(KeyBinding::new(
        "ctrl-tab",
        NextTab,
        Some("Explorer && !Input"),
    ));
    bindings.push(KeyBinding::new(
        "ctrl-shift-tab",
        PreviousTab,
        Some("Explorer && !Input"),
    ));
    bindings.push(KeyBinding::new(
        if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        },
        CopyFiles,
        Some("PluginResults"),
    ));
    cx.clear_key_bindings();
    cx.bind_keys(bindings);
    cx.global_mut::<KeymapState>().applied = Some(overrides.clone());
    Ok(())
}

#[cfg(all(test, feature = "visual-test"))]
mod tests {
    use super::{apply, register};
    use crate::app::{NextTab, PreviousTab};
    use aether_core::Settings;
    use gpui_kit::{KeyContext, TestAppContext};
    use serde_json::json;

    #[gpui_kit::test]
    fn tab_navigation_keymap_excludes_input_before_and_after_rebinding(cx: &mut TestAppContext) {
        cx.update(|cx| {
            register(cx);
            for changed in [false, true] {
                let mut settings = Settings::default();
                if changed {
                    settings
                        .set("shortcutOverrides", json!({"newTab":["cmd-alt-y"]}))
                        .unwrap();
                    apply(&settings, cx).unwrap();
                }
                let keymap_handle = cx.key_bindings();
                let keymap = keymap_handle.borrow();
                let bindings: Vec<_> = keymap
                    .bindings()
                    .filter(|binding| {
                        binding.action().as_any().is::<NextTab>()
                            || binding.action().as_any().is::<PreviousTab>()
                    })
                    .collect();
                assert_eq!(bindings.len(), 2);
                let workspace = KeyContext::parse("Explorer").unwrap();
                let completion = keymap
                    .bindings()
                    .find(|b| b.action().as_any().is::<crate::app::CompletePath>())
                    .unwrap()
                    .predicate()
                    .unwrap();
                let input = KeyContext::parse("Input").unwrap();
                assert!(
                    completion
                        .depth_of(&[workspace.clone(), input.clone()])
                        .is_none()
                );
                assert!(
                    completion
                        .depth_of(&[
                            workspace.clone(),
                            KeyContext::parse("AddressBar").unwrap(),
                            input
                        ])
                        .is_some()
                );
                for binding in bindings {
                    let predicate = binding.predicate().unwrap();
                    assert!(
                        predicate
                            .depth_of(std::slice::from_ref(&workspace))
                            .is_some()
                    );
                    let file_pane = [workspace.clone(), KeyContext::parse("FilePane").unwrap()];
                    assert!(predicate.depth_of(&file_pane).is_some());
                    for leaf in ["FilePane Input", "Settings Input", "Input"] {
                        let contexts = [workspace.clone(), KeyContext::parse(leaf).unwrap()];
                        assert!(
                            predicate.depth_of(&contexts).is_none(),
                            "tab shortcut matched {leaf} after_rebinding={changed}"
                        );
                    }
                }
            }
        });
    }
}
