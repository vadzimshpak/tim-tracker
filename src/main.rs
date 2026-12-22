#![forbid(unsafe_code)]

pub mod core;
pub mod model;
pub mod viewmodel;
pub mod view;
pub mod storage;

use crate::core::storage::Storage;
use crate::storage::memory::MemoryStorage;
use crate::view::mainview;
use crate::viewmodel::timeline::TimelineViewModel;

use rune::AppSpec;
use rune_kit::shell::PaneState;
use crate::viewmodel::timeline_entries::TimelineEntriesViewModel;

#[derive(Default, PartialEq, Clone)]
pub enum Page {
    #[default]
    Dashboard,
    Today,
    Projects,
    Settings
}

pub struct State {
    page: Page,
    sidebar: PaneState,
    timeline_vm: TimelineViewModel,
    timeline_entries_vm: TimelineEntriesViewModel,
    timer_running: bool,
    storage: Box<dyn Storage>
}

fn init() -> State {
    State {
        sidebar: PaneState::new(240.0)
            .range(180.0, 400.0),
        page: Page::Dashboard,
        timeline_vm: Default::default(),
        timeline_entries_vm: Default::default(),
        timer_running: false,
        storage: Box::new(MemoryStorage::new())
    }
}

fn main() {
    rune::App::new(
        AppSpec::new(
            "TiM",
            (1000., 600.),
            init,
            mainview::view,
        )
    ).run()
}
