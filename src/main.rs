#![forbid(unsafe_code)]

pub mod core;
pub mod model;
pub mod storage;
pub mod view;
pub mod viewmodel;

use crate::core::storage::Storage;
use crate::storage::memory::MemoryStorage;
use crate::view::mainview;
use crate::viewmodel::today::TodayViewModel;
use rune::AppSpec;
use rune_kit::shell::PaneState;

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Page {
    #[default]
    Dashboard,
    Today,
    Projects,
    Settings,
}

pub struct State {
    page: Page,
    sidebar: PaneState,
    today: TodayViewModel,
    storage: Box<dyn Storage>,
}

fn init() -> State {
    State {
        sidebar: PaneState::new(240.0).range(180.0, 400.0),
        page: Page::Dashboard,
        today: TodayViewModel::default(),
        storage: Box::new(MemoryStorage::new()),
    }
}

fn main() {
    rune::App::new(AppSpec {
        poll: Some(view::timer::poll),
        ..AppSpec::new("TiM", (1000., 600.), init, mainview::view)
    })
    .run()
}
