use crate::{
    pages::{Current, Pages},
    prelude::*,
};
use appporter_shared::config_file::ConfigFile as _;
use eframe::egui::Align2;

pub(super) struct App {
    pub(crate) state: State,
    pub(crate) pages: Pages,
    pub(crate) current: Current,
}

impl App {
    pub(super) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.all_styles_mut(|style| {
            if let Some(value) = style.text_styles.get_mut(&egui::TextStyle::Body) {
                value.size = 14.0;
            }
            if let Some(value) = style.text_styles.get_mut(&egui::TextStyle::Monospace) {
                value.size = 14.0;
            }
            if let Some(value) = style.text_styles.get_mut(&egui::TextStyle::Button) {
                value.size = 14.0;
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
            .anchor(Align2::LEFT_BOTTOM, [0.0, 0.0])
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
                ui.selectable_value(&mut self.current, Current::Home, "Home");
                ui.selectable_value(&mut self.current, Current::Library, "Library");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(&mut self.current, Current::Settings, "Settings");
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
