use crate::State;
use rune::{El, col};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .center()
        .px(24.0)
        .child(s.timeline.render(&s.timeline_vm))
}
