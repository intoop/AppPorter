use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::input::{Input, InputState};

pub(crate) struct TextField {
    input: Entity<InputState>,
}

impl TextField {
    pub(crate) fn new(default: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(|cx| InputState::new(window, cx).default_value(default.unwrap_or_default())),
        }
    }

    pub(crate) fn value(&self, cx: &App) -> ConfigValue {
        ConfigValue::Text(self.input.read(cx).value().to_string())
    }
}

impl Render for TextField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.input)
    }
}
