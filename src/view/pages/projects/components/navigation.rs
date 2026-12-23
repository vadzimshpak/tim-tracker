use crate::state::State;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Cursor, El, Tx};

pub(super) fn navigate(element: El, level: ProjectLevel) -> El {
    element
        .cursor(Cursor::Pointer)
        .role("button")
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.projects.level = level;
            s.refresh();
            tx.instant();
        })
}
