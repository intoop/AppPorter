use crate::prelude::*;

#[derive(Default)]
pub(crate) struct Home {
    input: String,
}

impl View for Home {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut State) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.vertical_centered(|ui| {
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                let mut row = |ui: &mut egui::Ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.input).desired_width(500.0));
                    if ui
                        .button(format!("{} Paste", ICON_CONTENT_PASTE.codepoint))
                        .clicked()
                        && let Ok(mut clipboard) = arboard::Clipboard::new()
                        && let Ok(text) = clipboard.get_text()
                    {
                        self.input = text;
                    }
                    if ui
                        .button(format!("{} Clear", ICON_CLOSE.codepoint))
                        .clicked()
                    {
                        self.input.clear();
                    }
                };

                let mut sizing = ui.new_child(
                    egui::UiBuilder::new()
                        .sizing_pass()
                        .invisible()
                        .layout(layout),
                );
                row(&mut sizing);
                let size = sizing.min_rect().size();

                ui.allocate_ui_with_layout(size, layout, &mut row);

                if ui
                    .button(format!("{} Continue", ICON_ARROW_CIRCLE_RIGHT.codepoint))
                    .clicked()
                {}
            });
        });
    }
}
