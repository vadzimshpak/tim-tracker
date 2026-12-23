use super::{rate_button, rename};
use crate::model::workspace::{ItemId, Task, TaskId, WorkspaceParams};
use crate::state::State;
use crate::viewmodel::today::ClockReading;
use rune::{Cursor, El, Tx, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

pub fn render(task: &Task, parent: WorkspaceParams, s: &State, k: &Kit) -> El {
    if task.completed {
        return archived_row(task, k);
    }
    let selected = s.selection.task == Some(task.id);
    let item = ItemId::Task(task.id);
    let title = rename::Title::new(item, &task.title, s.editors.rename.as_ref());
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
        .children(Some(rate_button::render(
            item,
            &task.params.resolve(parent),
            k,
        )))
        .children(title.button(k))
        .children((!title.is_editing()).then(|| complete_button(id, k)));
    if title.is_editing() {
        return row;
    }
    row.cursor(Cursor::Pointer)
        .role("option")
        .a11y_selected(selected)
        .hover(k.c.surface_hover)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Err(error) = s.toggle_task_selection(id, ClockReading::now()) {
                eprintln!("Could not change task selection: {error:?}");
                return;
            }
            if !s.today.is_timer_running() {
                crate::view::timer::cancel(tx);
            }
            s.refresh();
            tx.instant();
        })
}

fn complete_button(id: TaskId, k: &Kit) -> El {
    IconButton::from_el(icon(&glyphs::CHECK, 16.).color(k.c.text_muted))
        .variant(IconButtonVariant::Ghost)
        .size_px(28., 28.)
        .label("Complete task")
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Err(error) = s.complete_task(id, ClockReading::now()) {
                eprintln!("Could not complete task: {error:?}");
                return;
            }
            if !s.today.is_timer_running() {
                crate::view::timer::cancel(tx);
            }
            s.refresh();
            tx.instant();
        })
        .build(k)
        .key(format!("complete-task-{}", id.0))
}

fn archived_row(task: &Task, k: &Kit) -> El {
    row()
        .key(format!("completed-task-{}", task.id.0))
        .w_full()
        .h(48.)
        .items_center()
        .gap(12.)
        .px(16.)
        .radius(8.)
        .fill(k.c.surface_weak)
        .border(1., k.c.border_muted)
        .child(icon(&glyphs::CIRCLE_CHECK, 16.).color(k.c.text_accent))
        .child(
            text(task.title.clone())
                .font(k.ty.body)
                .color(k.c.text_muted)
                .truncate_fade(),
        )
}
