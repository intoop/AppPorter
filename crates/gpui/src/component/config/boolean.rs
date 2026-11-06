use crate::prelude::*;
use appporter_core::config::ConfigValue;
use gpui_kit::component::switch::Switch;

pub(crate) struct BooleanField {
    value: bool,
}

impl BooleanField {
    pub(crate) fn new(default: Option<bool>) -> Self {
        Self {
            value: default.unwrap_or_default(),
        }
    }

    pub(crate) fn value(&self) -> ConfigValue {
        ConfigValue::Boolean(self.value)
    }
}

impl Render for BooleanField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new(("switch", cx.entity_id()))
            .checked(self.value)
            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                this.value = *checked;
                cx.notify();
            }))
    }
}
