use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use rune::{El, Tx, col, text};
use rune_kit::{Button, Kit};

pub fn render(title: &'static str, detail: impl ToString, k: &Kit) -> El {
    col()
        .key("load-error")
        .w_full()
        .h_full()
        .min_h(0.)
        .tweak_standard_round()
        .center()
        .padding(16.)
        .gap(8.)
        .child(text(title).font(k.ty.body_medium).color(k.c.text_base))
        .child(
            text(detail.to_string())
                .font(k.ty.body)
                .color(k.c.text_muted)
                .truncate_fade(),
        )
        .child(
            Button::new("Retry")
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.refresh();
                    tx.instant();
                })
                .build(k)
                .key("retry-load"),
        )
}
