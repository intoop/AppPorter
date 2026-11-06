use crate::prelude::*;
use appporter_core::{config::ConfigValue, instance::ExecutableType};
use gpui_kit::component::radio::RadioGroup;

pub(crate) struct ExecutableTypeField {
    value: ExecutableType,
}

impl ExecutableTypeField {
    pub(crate) fn new(default: Option<ExecutableType>) -> Self {
        Self {
            value: default.unwrap_or(ExecutableType::Gui),
        }
    }

    pub(crate) fn value(&self) -> ConfigValue {
        ConfigValue::ExecutableType(self.value)
    }
}

impl Render for ExecutableTypeField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::horizontal(("radio", cx.entity_id()))
            .child("GUI")
            .child("CLI")
            .selected_index(Some(match self.value {
                ExecutableType::Gui => 0,
                ExecutableType::Cli => 1,
            }))
            .on_change(cx.listener(|this, selected: &usize, _, cx| {
                this.value = if *selected == 0 {
                    ExecutableType::Gui
                } else {
                    ExecutableType::Cli
                };
                cx.notify();
            }))
    }
}
