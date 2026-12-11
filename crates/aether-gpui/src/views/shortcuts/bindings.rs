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
            let action = cx
                .build_action(command.action, None)
                .map_err(|_| crate::i18n::UiError::from("快捷键配置无效，请恢复默认快捷键。"))?;
            bindings.push(
                KeyBinding::load(&key, action, context.clone(), false, None, cx).map_err(|_| {
                    crate::i18n::UiError::from("快捷键配置无效，请恢复默认快捷键。")
                })?,
            );
        }
    }
    bindings.push(KeyBinding::new("escape", Escape, Some("Explorer")));
    bindings.push(KeyBinding::new("ctrl-tab", NextTab, Some("Explorer")));
    bindings.push(KeyBinding::new(
        "ctrl-shift-tab",
        PreviousTab,
        Some("Explorer"),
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
