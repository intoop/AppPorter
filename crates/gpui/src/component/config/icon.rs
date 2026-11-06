use crate::prelude::*;
use appporter_core::config::{
    ConfigValue,
    icon::{self, Icon, IconFormat},
};
use gpui_kit::{
    ClickEvent, Image, ImageFormat, PathPromptOptions, img,
    component::button::Button,
};
use std::sync::Arc;

pub(crate) struct IconField {
    value: Option<(Icon, Arc<Image>)>,
}

impl IconField {
    pub(crate) fn new(default: Option<Icon>) -> Self {
        Self {
            value: default.map(|icon| {
                let image = Arc::new(Image::from_bytes(
                    match icon.format {
                        IconFormat::Ico => ImageFormat::Ico,
                        IconFormat::Png => ImageFormat::Png,
                    },
                    icon.bytes.clone(),
                ));
                (icon, image)
            }),
        }
    }

    pub(crate) fn value(&self) -> Option<ConfigValue> {
        self.value
            .as_ref()
            .map(|(icon, _)| ConfigValue::Icon(icon.clone()))
    }
}

impl Render for IconField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .children(
                self.value
                    .as_ref()
                    .map(|(_, image)| img(Arc::clone(image)).size_8()),
            )
            .child(
                Button::new(("browse", cx.entity_id()))
                    .label("Browse")
                    .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                        let paths = cx.prompt_for_paths(PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple: false,
                            prompt: None,
                        });
                        cx.spawn(async move |this, cx| {
                            let Ok(Ok(Some(paths))) = paths.await else {
                                return;
                            };
                            let Some(path) = paths.into_iter().next() else {
                                return;
                            };
                            match cx
                                .background_spawn(async move {
                                    icon::from_path(&path.to_string_lossy())
                                })
                                .await
                            {
                                Ok(icon) => {
                                    let image = Arc::new(Image::from_bytes(
                                        match icon.format {
                                            IconFormat::Ico => ImageFormat::Ico,
                                            IconFormat::Png => ImageFormat::Png,
                                        },
                                        icon.bytes.clone(),
                                    ));
                                    let _ = this.update(cx, |this, cx| {
                                        this.value = Some((icon, image));
                                        cx.notify();
                                    });
                                }
                                Err(err) => tracing::error!("Failed to load icon: {err}"),
                            }
                        })
                        .detach();
                    })),
            )
    }
}
