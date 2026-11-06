use crate::prelude::*;
use appporter_core::{config::ConfigValue, resource::windows::fs::RelPath};
use gpui_kit::{
    ClickEvent, ScrollStrategy,
    component::{
        WindowExt as _,
        button::{Button, ButtonVariants as _},
        dialog::{DialogClose, DialogFooter},
        list::ListItem,
        tree::{TreeItem, TreeState, tree},
    },
};

pub(crate) struct EntryField {
    value: Option<RelPath>,
    entries: Vec<RelPath>,
    tree: Entity<TreeState>,
}

impl EntryField {
    pub(crate) fn new(
        extensions: &[String],
        mut entries: Vec<RelPath>,
        default: Option<RelPath>,
        cx: &mut Context<Self>,
    ) -> Self {
        entries.retain(|path| {
            extensions.is_empty()
                || path
                    .segments()
                    .last()
                    .and_then(|name| name.rsplit_once('.'))
                    .is_some_and(|(_, extension)| {
                        extensions
                            .iter()
                            .any(|allowed| allowed.eq_ignore_ascii_case(extension))
                    })
        });
        entries.sort_by(|a, b| a.segments().cmp(b.segments()));

        let mut roots = Vec::new();
        let mut stack: Vec<(String, Vec<TreeItem>)> = Vec::new();
        for path in entries.iter().map(Some).chain([None]) {
            let (dirs, name) = match path.and_then(|path| path.segments().split_last()) {
                Some((name, dirs)) => (dirs, Some(name)),
                None => (&[][..], None),
            };

            let common = stack
                .iter()
                .zip(dirs)
                .take_while(|((dir, _), segment)| dir == *segment)
                .count();
            while stack.len() > common {
                let id = stack
                    .iter()
                    .map(|(dir, _)| dir.as_str())
                    .collect::<Vec<_>>()
                    .join("/");
                let Some((dir, children)) = stack.pop() else {
                    break;
                };
                let item = TreeItem::new(id, dir).children(children);
                match stack.last_mut() {
                    Some((_, parent)) => parent.push(item),
                    None => roots.push(item),
                }
            }

            let Some((path, name)) = path.zip(name) else {
                continue;
            };
            stack.extend(dirs[common..].iter().map(|dir| (dir.clone(), Vec::new())));
            let item = TreeItem::new(path.to_string(), name.clone());
            match stack.last_mut() {
                Some((_, parent)) => parent.push(item),
                None => roots.push(item),
            }
        }

        Self {
            value: default,
            entries,
            tree: cx.new(|cx| TreeState::new(cx).items(roots)),
        }
    }

    pub(crate) fn value(&self) -> Option<ConfigValue> {
        self.value.clone().map(ConfigValue::Entry)
    }
}

impl Render for EntryField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .children(self.value.as_ref().map(ToString::to_string))
            .child(
                Button::new(("browse", cx.entity_id()))
                    .label("Browse")
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        let id = this
                            .value
                            .as_ref()
                            .map(|value| SharedString::from(value.to_string()));
                        this.tree.update(cx, |tree, cx| {
                            let index = id.and_then(|id| {
                                tree.reveal_item(&id, ScrollStrategy::Top, cx);
                                tree.index_of(&id)
                            });
                            tree.set_selected_index(index, cx);
                        });

                        let entity = cx.entity();
                        let state = this.tree.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            let entity = entity.clone();
                            dialog
                                .title("Select entry")
                                .w(px(560.))
                                .child(div().h(px(360.)).child(tree(
                                    &state,
                                    |ix, entry, _, _, _| {
                                        ListItem::new(ix)
                                            .pl(px(8.) + px(16.) * entry.depth())
                                            .child(entry.item().label.clone())
                                    },
                                )))
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            DialogClose::new()
                                                .trigger(|button| button.label("Cancel")),
                                        )
                                        .child(
                                            Button::new("confirm").primary().label("OK").on_click(
                                                move |_, window, cx| {
                                                    let confirmed =
                                                        entity.update(cx, |this, cx| {
                                                            let Some(id) = this
                                                                .tree
                                                                .read(cx)
                                                                .selected_item()
                                                                .map(|item| item.id.clone())
                                                            else {
                                                                return false;
                                                            };
                                                            let Some(path) =
                                                                this.entries.iter().find(|path| {
                                                                    path.to_string() == id.as_str()
                                                                })
                                                            else {
                                                                return false;
                                                            };
                                                            this.value = Some(path.clone());
                                                            cx.notify();
                                                            true
                                                        });
                                                    if confirmed {
                                                        window.close_dialog(cx);
                                                    }
                                                },
                                            ),
                                        ),
                                )
                        });
                    })),
            )
    }
}
