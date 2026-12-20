use rune::{El};
use crate::{Page, State};

use crate::pages::dashboard;
use crate::pages::projects;
use crate::pages::settings;
use crate::pages::today;

pub fn render(s: &State, k: &rune_kit::Kit) -> El {
    match s.page {
        Page::Dashboard => dashboard::render(),
        Page::Today => today::render(s, k),
        Page::Projects => projects::render(),
        Page::Settings => settings::render(),
    }
}
