use super::rename;
use crate::model::workspace::{ItemId, Task};
use crate::state::RenameDraft;
use rune::{El, icon, row};
use rune_kit::{Kit, glyphs};

pub fn render(task: &Task, draft: Option<&RenameDraft>, k: &Kit) -> El {
    let item = ItemId::Task(task.id);
    let title = rename::Title::new(item, &task.title, draft);
    row()
        .key(format!("task-{}", task.id.0))
        .w_full()
        .h(48.)
        .items_center()
        .gap(12.)
        .px(16.)
        .radius(8.)
        .fill(k.c.surface_raised)
        .border(1., k.c.border_muted)
        .child(icon(&glyphs::FILE_TEXT, 16.).color(k.c.text_muted))
        .child(title.render(k.ty.body, k).grow(1.).min_w(0.))
        .children(title.button(k))
}
