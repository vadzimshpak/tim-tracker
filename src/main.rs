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
use crate::view::components::timeline::Timeline;

use rune::AppSpec;
use rune_kit::shell::PaneState;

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
    timeline: Timeline,
    timeline_vm: TimelineViewModel,
    storage: Box<dyn Storage>
}

fn init() -> State {
    State {
        sidebar: PaneState::new(240.0)
            .range(180.0, 400.0),
        page: Page::Dashboard,
        timeline: Default::default(),
        timeline_vm: Default::default(),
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
