use crate::prelude::*;
use appporter_core::{
    config::ConfigValue,
    resource::windows::fs::{PathRoot, RelPath, ResPath},
};
use gpui_kit::{ClickEvent, PathPromptOptions, component::button::Button};

pub(crate) struct PathField {
    value: Option<ResPath>,
}

impl PathField {
    pub(crate) fn new(default: Option<ResPath>) -> Self {
        Self { value: default }
    }

    pub(crate) fn value(&self) -> Option<ConfigValue> {
        self.value.clone().map(ConfigValue::Path)
    }
}

impl Render for PathField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .children(self.value.as_ref().map(ToString::to_string))
            .child(
                Button::new(("browse", cx.entity_id()))
                    .label("Browse")
                    .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                        let paths = cx.prompt_for_paths(PathPromptOptions {
                            files: false,
                            directories: true,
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
                            let _ = this.update(cx, |this, cx| {
                                this.value =
                                    Some(ResPath::new(PathRoot::Custom(path), RelPath::default()));
                                cx.notify();
                            });
                        })
                        .detach();
                    })),
            )
    }
}
