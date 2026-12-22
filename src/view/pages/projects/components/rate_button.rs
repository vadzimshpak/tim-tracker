use crate::model::workspace::{ItemId, WorkspaceParams};
use crate::state::{State, rate::RateDraft};
use rune::{Color, Cursor, El, Tx, row, text};
use rune_kit::Kit;

pub(super) fn render(item: ItemId, params: &WorkspaceParams, k: &Kit) -> El {
    let green = Color::srgb(0x36C987);
    let key = match item {
        ItemId::Workspace(id) => format!("rate-workspace-{}", id.0),
        ItemId::Project(id) => format!("rate-project-{}", id.0),
        ItemId::Task(id) => format!("rate-task-{}", id.0),
    };
    let value = format!("{} {}", params.currency().symbol(), params.rate());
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
        .hover(green.alpha(0.16))
        .child(
            text(value)
                .font(k.ty.body_medium)
                .color(green)
                .truncate_fade(),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.rate = RateDraft::open(s.storage.as_ref(), item);
            tx.instant();
        })
}
