use crate::model::workspace::Task;
use rune::{El, icon, row, text};
use rune_kit::{Kit, glyphs};

pub fn render(task: &Task, k: &Kit) -> El {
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
        .child(
            text(task.title.clone())
                .font(k.ty.body)
                .color(k.c.text_base)
                .truncate_fade(),
        )
}
