#![forbid(unsafe_code)]

mod view;
pub mod components;
pub mod pages;
pub mod core;

use rune::AppSpec;
use rune_kit::shell::{
    PaneState
};

#[derive(Default, PartialEq, Clone)]
pub enum Page {
    #[default]
    Dashboard,
    Today,
    Projects,
    Settings
}

#[derive(Default)]
pub struct State {
    sidebar: PaneState,
    page: Page,
    timeline: components::timeline::Timeline,
}

fn init() -> State {
    State {
        sidebar: PaneState::new(240.0)
            .range(180.0, 400.0),
        page: Page::Dashboard,
        timeline: Default::default(),
    }
}

fn main() {
    rune::App::new(
        AppSpec::new(
            "TiM",
            (1000., 600.),
            init,
            view::view,
        )
    ).run()
}
