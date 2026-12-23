use crate::state::State;
use rune::{Cursor, El, Tx, icon, row, text};
use rune_kit::{Kit, glyphs};

pub fn render(kind: &str, height: f32, k: &Kit) -> El {
    let key = format!("add-{kind}");
    row()
        .key(key.clone())
        .h(height)
        .center()
        .gap(8.)
        .radius(10.)
        .fill(k.c.surface_weak)
        .hover(k.c.surface_hover)
        .border(1., k.c.border_base)
        .cursor(Cursor::Pointer)
        .role("button")
        .child(icon(&glyphs::PLUS, 18.).color(k.c.text_base))
        .child(
            text(format!("Add {kind}"))
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Err(error) = s.projects.add(s.storage.as_mut()) {
                s.report_storage_error(&error);
                return;
            }
            s.refresh();
            tx.instant();
            tx.scroll_into_view(key.clone());
        })
}
