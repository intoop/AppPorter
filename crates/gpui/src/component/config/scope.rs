use crate::prelude::*;
use appporter_core::{config::ConfigValue, resource::Scope};
use gpui_kit::component::radio::RadioGroup;

pub(crate) struct ScopeField {
    value: Scope,
}

impl ScopeField {
    pub(crate) fn new(default: Option<Scope>) -> Self {
        Self {
            value: default.unwrap_or(Scope::CurrentUser),
        }
    }

    pub(crate) fn value(&self) -> ConfigValue {
        ConfigValue::Scope(self.value)
    }
}

impl Render for ScopeField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::horizontal(("radio", cx.entity_id()))
            .child("Current User")
            .child("All Users")
            .selected_index(Some(match self.value {
                Scope::CurrentUser => 0,
                Scope::AllUsers => 1,
            }))
            .on_change(cx.listener(|this, selected: &usize, _, cx| {
                this.value = if *selected == 0 {
                    Scope::CurrentUser
                } else {
                    Scope::AllUsers
                };
                cx.notify();
            }))
    }
}
