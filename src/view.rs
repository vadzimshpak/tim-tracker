//! View function for the app.
//! Under `rune dev`, edits to function bodies in this file patch live without restarting.

use rune::{Cx, El};
use rune_kit::{Kit, SplitView};
use crate::{State};
use crate::components::content;
use crate::components::sidebar;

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
