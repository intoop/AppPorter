use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::input::{InputState, NumberInput};

pub(crate) struct NumberField {
    input: Entity<InputState>,
}

impl NumberField {
    pub(crate) fn new(default: Option<i32>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(default.map(|value| value.to_string()).unwrap_or_default())
            }),
        }
    }

    pub(crate) fn value(&self, cx: &App) -> Option<ConfigValue> {
        self.input
            .read(cx)
            .value()
            .trim()
            .parse()
            .ok()
            .map(ConfigValue::Number)
    }
}

impl Render for NumberField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        NumberInput::new(&self.input)
    }
}
