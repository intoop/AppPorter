use crate::prelude::*;
use gpui_kit::component::input::*;

pub(crate) struct Home {
    input: Entity<InputState>,
}

impl Home {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(|cx| InputState::new(window, cx)),
        }
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.input).cleanable(true)
    }
}
