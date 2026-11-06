use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::{
    IndexPath,
    select::{Select, SelectState},
};

pub(crate) struct SelectField {
    select: Entity<SelectState<Vec<String>>>,
}

impl SelectField {
    pub(crate) fn new(
        options: Vec<String>,
        selected: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            select: cx
                .new(|cx| SelectState::new(options, selected.map(IndexPath::new), window, cx)),
        }
    }

    pub(crate) fn value(&self, cx: &App) -> ConfigValue {
        ConfigValue::Select(
            self.select
                .read(cx)
                .selected_value()
                .cloned()
                .into_iter()
                .collect(),
        )
    }
}

impl Render for SelectField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Select::new(&self.select)
    }
}
