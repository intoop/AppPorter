use crate::{component::home::Home, prelude::*};
use gpui_kit::{
    assets::IconName,
    component::{TitleBar, button::*},
};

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
            .child(
                TitleBar::new()
                    .child(div().child("AppPorter"))
                    .child(div().child(Button::new("settings").icon(IconName::Settings))),
            )
            .child(self.home.clone())
    }
}
