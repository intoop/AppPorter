use crate::{component::home::Home, prelude::*};

pub(super) struct App {
    home: Entity<Home>,
}

impl App {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            home: cx.new(|cx| Home::new(window, cx)),
        }
    }
}

impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                gpui_kit::component::TitleBar::new()
                    .child(div().child("AppPorter"))
                    .child(
                        div().child(
                            gpui_kit::component::button::Button::new("settings")
                                .icon(IconName::Settings),
                        ),
                    ),
            )
            .child(self.home.clone())
    }
}
