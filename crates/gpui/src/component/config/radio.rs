use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::radio::RadioGroup;

pub(crate) struct RadioField {
    options: Vec<String>,
    selected: Option<usize>,
}

impl RadioField {
    pub(crate) fn new(options: Vec<String>, selected: Option<usize>) -> Self {
        Self { options, selected }
    }

    pub(crate) fn value(&self) -> ConfigValue {
        ConfigValue::Select(
            self.selected
                .and_then(|selected| self.options.get(selected))
                .cloned()
                .into_iter()
                .collect(),
        )
    }
}

impl Render for RadioField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::horizontal(("radio", cx.entity_id()))
            .children(
                self.options
                    .iter()
                    .map(|option| SharedString::from(option.clone())),
            )
            .selected_index(self.selected)
            .on_change(cx.listener(|this, selected: &usize, _, cx| {
                this.selected = Some(*selected);
                cx.notify();
            }))
    }
}
