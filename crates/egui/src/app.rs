use crate::{
    pages::{Current, Pages},
    prelude::*,
};
use appporter_shared::config_file::ConfigFile as _;
use eframe::egui::Color32;

pub(super) struct App {
    pub(crate) state: State,
    pub(crate) pages: Pages,
    pub(crate) current: Current,
}

impl App {
    pub(super) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.options_mut(|option| {
            option.zoom_factor = 1.1;
            option.zoom_with_keyboard = false;
        });
        cc.egui_ctx.all_styles_mut(|style| {
            {
                let spacing = &mut style.spacing;
                spacing.item_spacing = [6.0, 4.0].into();
                spacing.window_margin = 4.into();
                spacing.scroll.content_margin = 4.into();
                spacing.menu_margin = 4.into();
                spacing.button_padding = [12.0, 0.0].into();
                spacing.interact_size = [60.0, 24.0].into();
            }
            {
                let visuals = &mut style.visuals;
                visuals.indent_has_left_vline = false;
                visuals.slider_trailing_fill = true;
                visuals.window_stroke.width = 0.8;
                visuals.window_stroke.color = Color32::from_rgb(230, 230, 230);
                visuals.window_corner_radius = 4.into();
                visuals.menu_corner_radius = 4.into();
                visuals.window_fill = Color32::from_rgb(255, 255, 255);
                visuals.panel_fill = Color32::from_rgb(255, 255, 255);
                {
                    let widgets = &mut style.visuals.widgets;
                    widgets.noninteractive.corner_radius = 4.into();
                    widgets.noninteractive.weak_bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.noninteractive.bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.noninteractive.bg_stroke.width = 0.8;
                    widgets.noninteractive.bg_stroke.color = Color32::from_rgb(230, 230, 230);
                    widgets.noninteractive.fg_stroke.color = Color32::from_rgb(0, 0, 0);
                    widgets.inactive.corner_radius = 4.into();
                    widgets.inactive.weak_bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.inactive.bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.inactive.bg_stroke.width = 0.8;
                    widgets.inactive.bg_stroke.color = Color32::from_rgb(230, 230, 230);
                    widgets.inactive.fg_stroke.color = Color32::from_rgb(0, 0, 0);
                    widgets.hovered.corner_radius = 4.into();
                    widgets.hovered.weak_bg_fill = Color32::from_rgb(245, 245, 245);
                    widgets.hovered.bg_fill = Color32::from_rgb(245, 245, 245);
                    widgets.hovered.bg_stroke.width = 0.8;
                    widgets.hovered.bg_stroke.color = Color32::from_rgb(230, 230, 230);
                    widgets.hovered.fg_stroke.color = Color32::from_rgb(0, 0, 0);
                    widgets.active.corner_radius = 4.into();
                    widgets.active.weak_bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.active.bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.active.bg_stroke.width = 0.8;
                    widgets.active.bg_stroke.color = Color32::from_rgb(230, 230, 230);
                    widgets.active.fg_stroke.color = Color32::from_rgb(0, 0, 0);
                    widgets.open.corner_radius = 4.into();
                    widgets.open.weak_bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.open.bg_fill = Color32::from_rgb(255, 255, 255);
                    widgets.open.bg_stroke.width = 0.8;
                    widgets.open.bg_stroke.color = Color32::from_rgb(230, 230, 230);
                    widgets.open.fg_stroke.color = Color32::from_rgb(0, 0, 0);
                }
            }
        });

        let runtime = tokio::runtime::Runtime::new().expect("failed to start tokio runtime");
        let settings = runtime
            .block_on(appporter_app::settings::Settings::read())
            .unwrap_or_default();

        let (accent_tx, accent) = tokio::sync::watch::channel(String::new());
        #[cfg(windows)]
        {
            let _guard = runtime.enter();
            appporter_app::windows::theme::init_theme(accent_tx);

            let ctx = cc.egui_ctx.clone();
            let mut accent = accent.clone();
            runtime.spawn(async move {
                while accent.changed().await.is_ok() {
                    ctx.request_repaint();
                }
            });
        }
        #[cfg(not(windows))]
        drop(accent_tx);

        let state = State {
            settings,
            runtime,
            accent,
        };
        state.apply_fonts(&cc.egui_ctx);
        state.apply_theme(&cc.egui_ctx);

        Self {
            state,
            pages: Pages::default(),
            current: Current::default(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Window::new("Settings")
            .default_open(false)
            .anchor(egui::Align2::LEFT_BOTTOM, [0.0, 0.0])
            .vscroll(true)
            .show(ui, |ui| {
                ui.clone().settings_ui(ui);
            });

        if self.state.accent.has_changed().unwrap_or(false) {
            self.state.accent.mark_unchanged();
            if self.state.settings.color.is_empty() {
                self.state.apply_theme(ui.ctx());
            }
        }

        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(format!("{} Home", ICON_HOME.codepoint))
                            .selected(self.current == Current::Home),
                    )
                    .clicked()
                {
                    self.current = Current::Home;
                }
                if ui
                    .add(
                        egui::Button::new(format!("{} Library", ICON_APPS.codepoint))
                            .selected(self.current == Current::Library),
                    )
                    .clicked()
                {
                    self.current = Current::Library;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(format!("{} Settings", ICON_SETTINGS.codepoint))
                                .selected(self.current == Current::Settings),
                        )
                        .clicked()
                    {
                        self.current = Current::Settings;
                    }
                })
            });
        });

        egui::CentralPanel::default().show(ui, |ui| match self.current {
            Current::Home => self.pages.home.ui(ui, &mut self.state),
            Current::Library => self.pages.library.ui(ui, &mut self.state),
            Current::Settings => self.pages.settings.ui(ui, &mut self.state),
        });
    }
}

pub(crate) trait View {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut State);
}
