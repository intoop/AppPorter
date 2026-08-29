use crate::prelude::*;

#[derive(Default)]
pub(crate) struct Library {}

impl View for Library {
    fn ui(&mut self, ui: &mut egui::Ui, state: &mut State) {}
}
