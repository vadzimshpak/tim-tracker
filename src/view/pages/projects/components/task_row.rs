use super::{rate_button, rename};
use crate::model::workspace::{ItemId, Task};
use crate::state::State;
use rune::{Cursor, El, Tx, icon, row};
use rune_kit::{Kit, glyphs};

pub fn render(task: &Task, s: &State, k: &Kit) -> El {
    let selected = s.selected_task == task.id;
    let item = ItemId::Task(task.id);
    let title = rename::Title::new(item, &task.title, s.rename.as_ref());
    let id = task.id;
    let (glyph, color, background, border) = if selected {
        (
            &glyphs::CIRCLE_CHECK,
            k.c.text_accent,
            k.c.bg_accent.alpha(0.12),
            k.c.border_focus,
        )
    } else {
        (
            &glyphs::FILE_TEXT,
            k.c.text_muted,
            k.c.surface_raised,
            k.c.border_muted,
        )
    };
    let row = row()
        .key(format!("task-{}", task.id.0))
        .w_full()
        .h(48.)
        .items_center()
        .gap(12.)
        .px(16.)
        .radius(8.)
        .fill(background)
        .border(1., border)
        .child(icon(glyph, 16.).color(color))
        .child(title.render(k.ty.body, k).grow(1.).min_w(0.))
        .children(
            s.storage
                .task_params(task.id)
                .map(|p| rate_button::render(item, p, k)),
        )
        .children(title.button(k));
    if title.is_editing() {
        return row;
    }
    row.cursor(Cursor::Pointer)
        .role("option")
        .a11y_selected(selected)
        .hover(k.c.surface_hover)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.selected_task = id;
            tx.instant();
        })
}
