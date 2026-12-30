use super::*;
use aether_core::{
    settings::theme_bindings::ThemeBinding,
    theme_plugins::{ThemePackage, ThemeRegistry},
};
use chrono::Timelike;
use std::time::Duration;

#[cfg(test)]
mod tests;

// 旧 ID 仅用于识别已持久化的设置，不再用于发现或渲染主题。
const RETIRED_ID: &str = "official.chinese-elegance";

fn migrate_binding(slot: &mut ThemeBinding, old: &ThemePackage, current: &ThemePackage) {
    let Some(reference) = slot.theme.as_mut().filter(|r| r.plugin_id == old.id) else {
        return;
    };
    let previous = old
        .contributes
        .palettes
        .iter()
        .find(|p| p.id == reference.palette_id);
    let revised = current
        .contributes
        .palettes
        .iter()
        .find(|p| p.id == reference.palette_id);
    // 改过的快照或已经没有对应项的配色独立保留，避免精确主题覆盖细调。
    if let Some(previous) = previous
        && let Some(colors) = previous.colors.as_ref()
        && slot.colors == colors.light
        && slot.accent_color == previous.seed
        && slot.surface_seed == previous.surface_seed
        && let Some(revised) = revised
        && let Some(updated) = revised.colors.as_ref()
    {
        reference.plugin_id.clone_from(&current.id);
        if slot.name == previous.name || slot.name == "当前配色" {
            slot.name.clone_from(&revised.name);
        }
        slot.accent_color.clone_from(&revised.seed);
        slot.surface_seed.clone_from(&revised.surface_seed);
        slot.exact_palette_colors = updated.exact;
        slot.colors.clone_from(&updated.light);
    } else {
        slot.theme = None;
    }
}

fn refresh_elegance(
    settings: &mut Settings,
    catalog: &[ThemePackage],
) -> aether_core::Result<bool> {
    let Some(current) = catalog.iter().find(|p| p.id == theme::ELEGANCE_V2_ID) else {
        return Ok(false);
    };
    let mut registry = ThemeRegistry::from_settings(settings);
    let retired = registry
        .packages
        .iter()
        .position(|p| p.package.id == RETIRED_ID)
        .map(|index| registry.packages.remove(index));
    let installed = registry
        .packages
        .iter_mut()
        .find(|p| p.package.id == current.id);
    // 仅替换同版本的内置修订，不覆盖手动安装的 2.0 或用户的启停选择。
    let mut prior = None;
    if let Some(installed) = installed {
        if installed.bundled
            && installed.package.version == current.version
            && installed.package != *current
        {
            prior = Some(std::mem::replace(&mut installed.package, current.clone()));
        }
    } else if let Some(old) = &retired {
        registry
            .packages
            .push(aether_core::theme_plugins::InstalledThemePackage {
                package: current.clone(),
                enabled: old.enabled,
                bundled: true,
            });
    }
    if retired.is_none() && prior.is_none() {
        return Ok(false);
    }
    let target = registry
        .packages
        .iter()
        .find(|p| p.package.id == current.id)
        .expect("installed replacement");
    let mut bindings = settings.theme_bindings()?;
    for slot in [&mut bindings.light, &mut bindings.dark] {
        if let Some(old) = &prior {
            migrate_binding(slot, old, &target.package);
        }
        if let Some(old) = &retired {
            migrate_binding(slot, &old.package, &target.package);
        }
    }
    if let Some(active) = &mut registry.active
        && active.plugin_id == RETIRED_ID
    {
        if target.enabled
            && target
                .package
                .contributes
                .palettes
                .iter()
                .any(|p| p.id == active.palette_id)
        {
            active.plugin_id.clone_from(&current.id);
        } else {
            registry.clear();
        }
    }
    let mut next = settings.clone();
    next.set("themePlugins", serde_json::to_value(registry)?)?;
    if settings.values.contains_key("themeBindings") {
        next.set("themeBindings", serde_json::to_value(bindings)?)?;
    }
    *settings = next;
    Ok(true)
}

impl Explorer {
    pub(crate) fn scheduled_dark_for(&self, settings: &Settings) -> bool {
        let system = aether_platform::appearance::system_appearance().map_or(self.dark, |s| s.dark);
        let now = chrono::Local::now();
        settings.resolved_theme_dark(system, now.hour() * 60 + now.minute())
    }

    pub(super) fn prepare_theme_binding(&mut self, cx: &mut Context<Self>) {
        let dark = self.scheduled_dark_for(&self.settings);
        let legacy = !self.settings.values.contains_key("themeBindings");
        let result = self
            .settings
            .ensure_theme_bindings(dark)
            .and_then(|_| {
                refresh_elegance(&mut self.settings, &self.plugin_workbench.available_themes)
            })
            .and_then(|updated| {
                if self.theme_binding_slot != Some(dark) || updated {
                    self.settings.activate_theme_binding(dark)?;
                }
                Ok(updated)
            });
        match result {
            Ok(updated) => {
                self.dark = dark;
                self.theme_binding_slot = Some(dark);
                if legacy || updated {
                    self.settings_dirty = true;
                    self.flush_settings(cx);
                }
            }
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
    }

    pub(crate) fn remember_current_theme(&mut self) -> aether_core::Result<()> {
        let name = theme::SEEDS
            .iter()
            .find(|(_, seed)| *seed == theme::seed(&self.settings))
            .filter(|_| theme::active_palette(&self.settings).is_none())
            .map(|(name, _)| *name);
        self.settings.remember_theme_binding(self.dark, name)
    }

    pub(super) fn refresh_scheduled_theme(&mut self, cx: &mut Context<Self>) {
        if self.theme_binding_slot.is_some()
            && matches!(self.settings.string("mode"), "auto" | "schedule")
            && self.scheduled_dark_for(&self.settings) != self.dark
        {
            self.apply_theme(cx);
        }
    }

    pub(super) fn start_theme_schedule(&mut self, cx: &mut Context<Self>) {
        self.window_tasks.push(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(15))
                    .await;
                if this
                    .update(cx, |this, cx| this.refresh_scheduled_theme(cx))
                    .is_err()
                {
                    break;
                }
            }
        }));
    }
}
