use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::checkbox::Checkbox;

pub(crate) struct MultipleField {
    options: Vec<(String, bool)>,
}

impl MultipleField {
    pub(crate) fn new(options: Vec<String>, selected: Option<usize>) -> Self {
        Self {
            options: options
                .into_iter()
                .enumerate()
                .map(|(index, option)| (option, selected == Some(index)))
                .collect(),
        }
    }

    pub(crate) fn value(&self) -> ConfigValue {
        ConfigValue::Select(
            self.options
                .iter()
                .filter(|(_, checked)| *checked)
                .map(|(option, _)| option.clone())
                .collect(),
        )
    }
}

impl Render for MultipleField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .children(
                self.options
                    .iter()
                    .enumerate()
                    .map(|(index, (option, checked))| {
                        Checkbox::new(index)
                            .label(SharedString::from(option.clone()))
                            .checked(*checked)
                            .on_change(cx.listener(move |this, checked: &bool, _, cx| {
                                if let Some((_, value)) = this.options.get_mut(index) {
                                    *value = *checked;
                                    cx.notify();
                                }
                            }))
                    }),
            )
    }
}
