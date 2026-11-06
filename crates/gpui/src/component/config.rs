mod boolean;
mod entry;
mod executable_type;
mod icon;
mod multiple;
mod number;
mod path;
mod radio;
mod scope;
mod select;
mod text;

use crate::prelude::*;
use appporter_core::{
    config::{ConfigValuePayload, FieldType, SelectType},
    porter::declare,
};
use boolean::BooleanField;
use entry::EntryField;
use executable_type::ExecutableTypeField;
use gpui_kit::{
    ClickEvent,
    component::{
        button::{Button, ButtonVariants as _},
        carousel::*,
        form::{field, v_form},
    },
};
use icon::IconField;
use multiple::MultipleField;
use number::NumberField;
use path::PathField;
use radio::RadioField;
use scope::ScopeField;
use select::SelectField;
use std::{ops::Range, sync::mpsc};
use text::TextField;
use uuid::Uuid;

enum FieldState {
    Text(Entity<TextField>),
    Number(Entity<NumberField>),
    Boolean(Entity<BooleanField>),
    Select(Entity<SelectField>),
    Radio(Entity<RadioField>),
    Multiple(Entity<MultipleField>),
    Icon(Entity<IconField>),
    Entry(Entity<EntryField>),
    ExecutableType(Entity<ExecutableTypeField>),
    Scope(Entity<ScopeField>),
    Path(Entity<PathField>),
}

struct Page {
    id: Uuid,
    response: mpsc::Sender<ConfigValuePayload>,
    sections: Vec<(Option<SharedString>, Range<usize>)>,
    fields: Vec<(SharedString, FieldState)>,
}

pub(crate) struct Config {
    pages: Vec<Page>,
    carousel: Entity<CarouselState>,
}

impl Config {
    pub(crate) fn new(
        identifier: String,
        input: appporter_core::input::Input,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (sender, receiver) = async_channel::unbounded();

        appporter_core::config::set_handler(move |request| {
            let _ = sender.send_blocking(request);
        });

        cx.background_spawn(async move {
            match declare(&identifier, input, &Uuid::new_v4()) {
                Ok(instance) => todo!(),
                Err(err) => tracing::error!("Failed to declare instance: {err}"),
            }
        })
        .detach();

        cx.spawn_in(window, async move |this, cx| {
            while let Ok(request) = receiver.recv().await {
                let _ = this.update_in(cx, |this, window, cx| {
                    let mut sections = Vec::new();
                    let mut fields = Vec::new();

                    for section in request.payload.config.0 {
                        let start = fields.len();

                        for config_field in section.fields {
                            let state = match config_field.r#type {
                                FieldType::Text { default } => FieldState::Text(
                                    cx.new(|cx| TextField::new(default, window, cx)),
                                ),
                                FieldType::Number { default } => FieldState::Number(
                                    cx.new(|cx| NumberField::new(default, window, cx)),
                                ),
                                FieldType::Boolean { default } => {
                                    FieldState::Boolean(cx.new(|_| BooleanField::new(default)))
                                }
                                FieldType::Select {
                                    r#type,
                                    options,
                                    expanded,
                                    default,
                                } => {
                                    let selected = default.and_then(|default| {
                                        options.iter().position(|option| *option == default)
                                    });

                                    match (r#type, expanded) {
                                        (SelectType::Single, true) => FieldState::Radio(
                                            cx.new(|_| RadioField::new(options, selected)),
                                        ),
                                        (SelectType::Single, false) => {
                                            FieldState::Select(cx.new(|cx| {
                                                SelectField::new(options, selected, window, cx)
                                            }))
                                        }
                                        (SelectType::Multiple, _) => FieldState::Multiple(
                                            cx.new(|_| MultipleField::new(options, selected)),
                                        ),
                                    }
                                }
                                FieldType::Icon { default } => {
                                    FieldState::Icon(cx.new(|_| IconField::new(default)))
                                }
                                FieldType::Entry {
                                    extensions,
                                    entries,
                                    default,
                                } => FieldState::Entry(cx.new(|cx| {
                                    EntryField::new(&extensions, entries, default, cx)
                                })),
                                FieldType::ExecutableType { default } => FieldState::ExecutableType(
                                    cx.new(|_| ExecutableTypeField::new(default)),
                                ),
                                FieldType::Scope { default } => {
                                    FieldState::Scope(cx.new(|_| ScopeField::new(default)))
                                }
                                FieldType::Path { default } => {
                                    FieldState::Path(cx.new(|_| PathField::new(default)))
                                }
                            };

                            fields.push((SharedString::from(config_field.id), state));
                        }

                        sections.push((section.id.map(SharedString::from), start..fields.len()));
                    }

                    this.pages.push(Page {
                        id: request.payload.id,
                        response: request.response,
                        sections,
                        fields,
                    });

                    let count = this.pages.len();
                    this.carousel
                        .update(cx, |state, cx| state.set_item_count(count, cx));
                    cx.notify();
                });
            }
        })
        .detach();

        Self {
            pages: Vec::new(),
            carousel: cx.new(|_| CarouselState::new(0)),
        }
    }
}

impl Render for Config {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let carousel = &self.carousel;

        Carousel::new("config", carousel)
            .child(
                CarouselContent::new(carousel).children(self.pages.iter().enumerate().map(
                    |(page_index, page)| {
                        CarouselItem::new(
                            SharedString::from(page.id.to_string()),
                            page_index,
                            carousel,
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .children(page.sections.iter().map(|(title, range)| {
                                    div().flex().flex_col().gap_2().children(title.clone()).child(
                                        v_form().children(
                                            page.fields
                                                .iter()
                                                .skip(range.start)
                                                .take(range.len())
                                                .map(|(label, state)| {
                                                    field().label(label.clone()).child(match state {
                                                        FieldState::Text(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Number(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Boolean(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Select(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Radio(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Multiple(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Icon(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Entry(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::ExecutableType(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Scope(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                        FieldState::Path(field) => {
                                                            field.clone().into_any_element()
                                                        }
                                                    })
                                                }),
                                        ),
                                    )
                                }))
                                .child(
                                    Button::new("submit")
                                        .primary()
                                        .label("Submit")
                                        .on_click(cx.listener(
                                            move |this, _: &ClickEvent, _, cx| {
                                                let Some(page) = this.pages.get(page_index) else {
                                                    return;
                                                };

                                                let Some(config_values) = page
                                                    .fields
                                                    .iter()
                                                    .map(|(_, state)| match state {
                                                        FieldState::Text(field) => {
                                                            Some(field.read(cx).value(cx))
                                                        }
                                                        FieldState::Number(field) => {
                                                            field.read(cx).value(cx)
                                                        }
                                                        FieldState::Boolean(field) => {
                                                            Some(field.read(cx).value())
                                                        }
                                                        FieldState::Select(field) => {
                                                            Some(field.read(cx).value(cx))
                                                        }
                                                        FieldState::Radio(field) => {
                                                            Some(field.read(cx).value())
                                                        }
                                                        FieldState::Multiple(field) => {
                                                            Some(field.read(cx).value())
                                                        }
                                                        FieldState::Icon(field) => {
                                                            field.read(cx).value()
                                                        }
                                                        FieldState::Entry(field) => {
                                                            field.read(cx).value()
                                                        }
                                                        FieldState::ExecutableType(field) => {
                                                            Some(field.read(cx).value())
                                                        }
                                                        FieldState::Scope(field) => {
                                                            Some(field.read(cx).value())
                                                        }
                                                        FieldState::Path(field) => {
                                                            field.read(cx).value()
                                                        }
                                                    })
                                                    .collect::<Option<Vec<_>>>()
                                                else {
                                                    return;
                                                };

                                                let page = this.pages.remove(page_index);
                                                let _ = page.response.send(ConfigValuePayload {
                                                    id: page.id,
                                                    config_values,
                                                });

                                                let count = this.pages.len();
                                                this.carousel.update(cx, |state, cx| {
                                                    state.set_item_count(count, cx);
                                                });
                                                cx.notify();
                                            },
                                        )),
                                ),
                        )
                    },
                )),
            )
            .child(CarouselPrevious::new(carousel))
            .child(CarouselNext::new(carousel))
    }
}
