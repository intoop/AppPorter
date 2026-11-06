use crate::{
    component::{
        config::Config,
        home::{Continue, Home},
    },
    prelude::*,
};
use gpui_kit::Subscription;

pub(super) struct App {
    home: Entity<Home>,
    config: Option<Entity<Config>>,
    _subscription: Subscription,
}

impl App {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let home = cx.new(|cx| Home::new(window, cx));
        let subscription =
            cx.subscribe_in(&home, window, |this, _, event: &Continue, window, cx| {
                this.config = Some(cx.new(|cx| {
                    Config::new(event.identifier.clone(), event.input.clone(), window, cx)
                }));
                cx.notify();
            });

        Self {
            home,
            config: None,
            _subscription: subscription,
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
            .child(match &self.config {
                Some(config) => config.clone().into_any_element(),
                None => self.home.clone().into_any_element(),
            })
    }
}
