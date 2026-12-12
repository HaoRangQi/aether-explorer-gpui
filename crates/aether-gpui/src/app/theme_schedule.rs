use super::*;
use chrono::Timelike;
use std::time::Duration;

impl Explorer {
    fn scheduled_dark(&self) -> bool {
        let system = aether_platform::appearance::system_appearance().map_or(self.dark, |s| s.dark);
        let now = chrono::Local::now();
        self.settings
            .resolved_theme_dark(system, now.hour() * 60 + now.minute())
    }

    pub(super) fn prepare_theme_binding(&mut self, cx: &mut Context<Self>) {
        let dark = self.scheduled_dark();
        let legacy = !self.settings.values.contains_key("themeBindings");
        let result = self.settings.ensure_theme_bindings(dark).and_then(|_| {
            if self.theme_binding_slot != Some(dark) {
                self.settings.activate_theme_binding(dark)?;
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                self.dark = dark;
                self.theme_binding_slot = Some(dark);
                if legacy {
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
            && self.scheduled_dark() != self.dark
        {
            self.apply_theme(cx);
        }
    }

    pub(super) fn start_theme_schedule(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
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
        })
        .detach();
    }
}
