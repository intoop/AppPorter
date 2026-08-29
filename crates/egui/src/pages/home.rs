use crate::prelude::*;

#[derive(Default)]
pub(crate) struct Home {}

impl View for Home {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut State) {}
}
