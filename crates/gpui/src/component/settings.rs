use crate::prelude::*;
use gpui_kit::component::{ActiveTheme as _, group_box::GroupBoxVariant, setting::*};

pub(crate) struct Settings {}

impl Settings {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        gpui_kit::component::setting::Settings::new("app-settings")
            .with_size(Size::Medium)
            .with_group_variant(GroupBoxVariant::Outline)
            .pages(vec![
                SettingPage::new("General")
                    .resettable(true)
                    .default_open(true)
                    .groups(vec![
                        SettingGroup::new().title("Appearance").items(vec![
                            SettingItem::new(
                                "Dark Mode",
                                SettingField::switch(
                                    |cx: &App| cx.theme().mode.is_dark(),
                                    |val: bool, cx: &mut App| {
                                        // Handle theme change
                                    },
                                ),
                            )
                            .description("Switch between light and dark themes."),
                        ]),
                        SettingGroup::new().title("Font").items(vec![
                            SettingItem::new(
                                "Font Family",
                                SettingField::dropdown(
                                    vec![
                                        ("Arial".into(), "Arial".into()),
                                        ("Helvetica".into(), "Helvetica".into()),
                                    ],
                                    |cx: &App| "Arial".into(),
                                    |val: SharedString, cx: &mut App| {
                                        // Handle font change
                                    },
                                ),
                            ),
                            SettingItem::new(
                                "Font Size",
                                SettingField::number_input(
                                    NumberFieldOptions {
                                        min: 8.0,
                                        max: 72.0,
                                        ..Default::default()
                                    },
                                    |cx: &App| 14.0,
                                    |val: f64, cx: &mut App| {
                                        // Handle size change
                                    },
                                ),
                            ),
                        ]),
                    ]),
                SettingPage::new("Software Update").resettable(true).group(
                    SettingGroup::new().title("Updates").items(vec![
                        SettingItem::new(
                            "Auto Update",
                            SettingField::switch(
                                |cx: &App| true,
                                |val: bool, cx: &mut App| {
                                    // Handle auto update
                                },
                            ),
                        )
                        .description("Automatically download and install updates."),
                    ]),
                ),
            ])
    }
}
