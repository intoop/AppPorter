use crate::prelude::*;
use appporter_app::settings::{LanguageType, ThemeType};
use appporter_shared::config_file::ConfigFile as _;

pub(crate) struct State {
    pub(crate) settings: appporter_app::settings::Settings,
    pub(crate) runtime: tokio::runtime::Runtime,
    pub(crate) accent: tokio::sync::watch::Receiver<String>,
}

impl State {
    pub(crate) fn apply_fonts(&self, ctx: &egui::Context) {
        let mut presets = vec![
            egui_system_fonts::FontPreset::Latin,
            egui_system_fonts::FontPreset::SimplifiedChinese,
            egui_system_fonts::FontPreset::TraditionalChinese,
            egui_system_fonts::FontPreset::Japanese,
            egui_system_fonts::FontPreset::Korean,
            egui_system_fonts::FontPreset::Cyrillic,
        ];
        presets.swap(
            1,
            match self.settings.language {
                LanguageType::ZhHant => 2,
                LanguageType::Ja => 3,
                LanguageType::Ko => 4,
                _ => 1,
            },
        );
        egui_system_fonts::set_with_presets(ctx, presets, egui_system_fonts::FontStyle::Sans);
    }

    pub(crate) fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.settings.theme {
            ThemeType::System => egui::ThemePreference::System,
            ThemeType::Light => egui::ThemePreference::Light,
            ThemeType::Dark => egui::ThemePreference::Dark,
        });

        let color = if self.settings.color.is_empty() {
            self.accent.borrow().clone()
        } else {
            self.settings.color.clone()
        };

        if let Ok(color) = egui::Color32::from_hex(&color) {
            ctx.all_styles_mut(|style| {
                style.visuals.selection.bg_fill = color;
                style.visuals.hyperlink_color = color;
            });
        }
    }

    pub(crate) fn save(&self) {
        if let Err(error) = self.runtime.block_on(self.settings.save()) {
            tracing::error!(?error, "failed to save settings");
        }
    }
}
