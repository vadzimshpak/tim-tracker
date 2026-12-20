use crate::{Page, State};
use rune::El;

use crate::view::pages::dashboard;
use crate::view::pages::projects;
use crate::view::pages::settings;
use crate::view::pages::today;

pub fn render(s: &State, k: &rune_kit::Kit) -> El {
    match s.page {
        Page::Dashboard => dashboard::render(),
        Page::Today => today::render(s, k),
        Page::Projects => projects::render(),
        Page::Settings => settings::render(),
    }
}
