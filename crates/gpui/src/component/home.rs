use crate::prelude::*;
use appporter_core::{
    input::{Input as PorterInput, get_input_value},
    porter::get_matching_porters,
};
use gpui_kit::{
    EventEmitter,
    component::{button::*, input::*},
};

pub(crate) struct Continue {
    pub(crate) identifier: String,
    pub(crate) input: PorterInput,
}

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

impl EventEmitter<Continue> for Home {}

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                Input::new(&self.input)
                    .w_3_4()
                    .max_w(rems(50.))
                    .cleanable(true)
                    .large()
                    .suffix(
                        Button::new("paste")
                            .label("Paste")
                            .icon(IconName::ClipboardPaste)
                            .compact()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(text) =
                                    cx.read_from_clipboard().and_then(|item| item.text())
                                {
                                    this.input
                                        .update(cx, |state, cx| state.set_value(text, window, cx));
                                }
                            })),
                    ),
            )
            .child(
                Button::new("continue")
                    .label("Continue")
                    .icon(IconName::CircleArrowRight)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let value = this.input.read(cx).value();
                        if let Some(input) = get_input_value(&value) {
                            match get_matching_porters(&input).as_slice() {
                                [manifest] => cx.emit(Continue {
                                    identifier: manifest.identifier.clone(),
                                    input,
                                }),
                                _ => todo!(),
                            }
                        }
                    })),
            )
    }
}
