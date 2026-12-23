use crate::model::workspace::{ItemId, WorkspaceParams};
use crate::state::{State, rate::RateDraft};
use crate::view::components::hourly_rate;
use rune::{Cursor, El, Tx, row};
use rune_kit::Kit;

pub(super) fn render(item: ItemId, params: &WorkspaceParams, k: &Kit) -> El {
    let key = match item {
        ItemId::Workspace(id) => format!("rate-workspace-{}", id.0),
        ItemId::Project(id) => format!("rate-project-{}", id.0),
        ItemId::Task(id) => format!("rate-task-{}", id.0),
    };
    let value = hourly_rate::label(params.hourly_rate);
    row()
        .key(key)
        .h(28.)
        .px(7.)
        .center()
        .shrink()
        .min_w(0.)
        .radius(6.)
        .role("button")
        .label(format!("Hourly rate: {value}"))
        .cursor(Cursor::Pointer)
        .hover(hourly_rate::color().alpha(0.16))
        .child(hourly_rate::render(value, k).truncate_fade())
        .on_press(move |s: &mut State, tx: &mut Tx| {
            match RateDraft::open(s.storage.as_ref(), item) {
                Ok(draft) => s.editors.rate = Some(draft),
                Err(error) => s.report_storage_error(&error),
            }
            tx.instant();
        })
}
