use crate::model::workspace::ItemId;
use crate::state::{RenameDraft, State};
use rune::{El, Icon, Key, Mods, TextEdit, TextStyle, Tx, icon, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, TextInput};

static PENCIL: Icon = Icon {
    name: "rename-pencil",
    view: 16.0,
    body: r#"<path d="M2 14l3.5-.8L14 4.7 11.3 2 2.8 10.5 2 14zm7.5-10.2l2.7 2.7" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>"#,
};

pub(super) struct Title<'a> {
    item: ItemId,
    value: &'a str,
    editor: Option<&'a TextEdit>,
}

impl<'a> Title<'a> {
    pub fn new(item: ItemId, value: &'a str, draft: Option<&'a RenameDraft>) -> Self {
        Self {
            item,
            value,
            editor: draft.filter(|d| d.item == item).map(|d| &d.editor),
        }
    }

    pub fn is_editing(&self) -> bool {
        self.editor.is_some()
    }

    pub fn button(&self, k: &Kit) -> Option<El> {
        if self.is_editing() {
            return None;
        }
        let item = self.item;
        let value = self.value.to_owned();
        let key = match item {
            ItemId::Workspace(id) => format!("rename-workspace-{}", id.0),
            ItemId::Project(id) => format!("rename-project-{}", id.0),
            ItemId::Task(id) => format!("rename-task-{}", id.0),
        };
        Some(
            IconButton::from_el(icon(&PENCIL, 15.).color(k.c.text_muted))
                .variant(IconButtonVariant::Ghost)
                .size_px(28., 28.)
                .label("Rename")
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    let mut editor = TextEdit::new(value.clone());
                    editor.set_selection(0, value.len());
                    s.editors.rename = Some(RenameDraft { item, editor });
                    tx.instant();
                    tx.focus("rename-input", false);
                })
                .build(k)
                .key(key),
        )
    }

    pub fn render(&self, style: TextStyle, k: &Kit) -> El {
        let Some(editor) = self.editor else {
            return text(self.value.to_owned())
                .font(style)
                .color(k.c.text_base)
                .truncate_fade();
        };
        let item = self.item;
        TextInput::new(editor)
            .width(None)
            .height(28.)
            .text_style(style)
            .label("Name")
            .placeholder("Enter a name")
            .on_edit_opt(move |s: &mut State| {
                s.editors
                    .rename
                    .as_mut()
                    .filter(|d| d.item == item)
                    .map(|d| &mut d.editor)
            })
            .on_key_preview(move |s: &mut State, ev, tx| {
                let Some(draft) = s.editors.rename.as_ref().filter(|d| d.item == item) else {
                    return false;
                };
                if ev.mods != Mods::NONE || draft.editor.preedit().is_some() {
                    return false;
                }
                match ev.key {
                    Key::Escape => (),
                    Key::Enter => {
                        if draft.editor.text.trim().is_empty() {
                            return true;
                        }
                        if let Err(error) = s.storage.rename(item, &draft.editor.text) {
                            s.report_storage_error(&error);
                            return true;
                        }
                    }
                    _ => return false,
                }
                s.editors.rename = None;
                s.refresh();
                tx.instant();
                true
            })
            .on_blur(move |s: &mut State, tx: &mut Tx| {
                if s.editors.rename.as_ref().is_some_and(|d| d.item == item) {
                    s.editors.rename = None;
                    tx.instant();
                }
            })
            .build(k)
            .key("rename-input")
    }
}
