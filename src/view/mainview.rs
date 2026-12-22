use crate::State;
use crate::view::components::content;
use crate::view::components::sidebar;
use rune::{Cx, El};
use rune_kit::{Kit, SplitView};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Kit::neutral(cx.system_dark());

    SplitView::new(content::render(s, &k))
        .sidebar(
            &s.sidebar,
            |s: &mut State| &mut s.sidebar,
            sidebar::render(s, &k),
        )
        .build(&k)
}
