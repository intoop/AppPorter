use crate::prelude::*;
use appporter_app::settings::{LanguageType, ThemeType};

#[derive(Default)]
pub(crate) struct Settings {}

impl View for Settings {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut State) {
        let mut changed = false;
        let mut language_changed = false;
        let mut theme_changed = false;

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("settings").show(ui, |ui| {
                let languages = [
                    (LanguageType::En, "English"),
                    (LanguageType::ZhHans, "简体中文"),
                    (LanguageType::ZhHant, "繁體中文"),
                    (LanguageType::Fr, "Français"),
                    (LanguageType::De, "Deutsch"),
                    (LanguageType::Es, "Español"),
                    (LanguageType::Ja, "日本語"),
                    (LanguageType::Ko, "한국어"),
                    (LanguageType::Ru, "Русский"),
                ];

                ui.label(format!("{} Language", ICON_LANGUAGE.codepoint));
                egui::ComboBox::from_id_salt("language")
                    .selected_text(
                        languages
                            .iter()
                            .find(|(language, _)| *language == state.settings.language)
                            .map_or("", |(_, label)| *label),
                    )
                    .show_ui(ui, |ui| {
                        for (language, label) in languages {
                            if ui
                                .selectable_value(&mut state.settings.language, language, label)
                                .changed()
                            {
                                changed = true;
                                language_changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label(format!("{} Theme", ICON_CONTRAST.codepoint));
                ui.horizontal(|ui| {
                    for (theme, label) in [
                        (
                            ThemeType::System,
                            format!("{} System", ICON_SYNC_DESKTOP.codepoint),
                        ),
                        (
                            ThemeType::Light,
                            format!("{} Light", ICON_LIGHT_MODE.codepoint),
                        ),
                        (
                            ThemeType::Dark,
                            format!("{} Dark", ICON_DARK_MODE.codepoint),
                        ),
                    ] {
                        if ui
                            .selectable_value(&mut state.settings.theme, theme, label)
                            .changed()
                        {
                            changed = true;
                            theme_changed = true;
                        }
                    }
                });
                ui.end_row();

                ui.label(format!("{} Accent color", ICON_PALETTE.codepoint));
                ui.horizontal(|ui| {
                    let mut color = egui::Color32::from_hex(&state.settings.color)
                        .unwrap_or(ui.visuals().selection.bg_fill);
                    if egui::widgets::color_picker::color_edit_button_srgba(
                        ui,
                        &mut color,
                        egui::widgets::color_picker::Alpha::Opaque,
                    )
                    .changed()
                    {
                        state.settings.color =
                            format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
                        changed = true;
                        theme_changed = true;
                    }

                    if ui
                        .add_enabled(
                            !state.settings.color.is_empty(),
                            egui::Button::new(format!(
                                "{} Follow system",
                                ICON_SYNC_DESKTOP.codepoint
                            )),
                        )
                        .clicked()
                    {
                        state.settings.color.clear();
                        changed = true;
                        theme_changed = true;
                    }
                });
                ui.end_row();

                ui.label(format!(
                    "{} Minimize to tray on close",
                    ICON_BOTTOM_DRAWER.codepoint
                ));
                changed |= ui
                    .checkbox(&mut state.settings.minimize_to_tray_on_close, "")
                    .changed();
                ui.end_row();

                ui.label(format!(
                    "{} Start with the system",
                    ICON_POWER_SETTINGS_NEW.codepoint
                ));
                changed |= ui.checkbox(&mut state.settings.auto_startup, "").changed();
                ui.end_row();

                #[cfg(windows)]
                {
                    ui.label(format!("{} Show in context menu", ICON_MENU_OPEN.codepoint));
                    changed |= ui.checkbox(&mut state.settings.context_menu, "").changed();
                    ui.end_row();
                }
            });
        });

        if language_changed {
            state.apply_fonts(ui.ctx());
        }
        if theme_changed {
            state.apply_theme(ui.ctx());
        }
        if changed {
            state.save();
        }
    }
}
