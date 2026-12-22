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
use chrono::Local;
use rune::{AppSpec, Tx, WakeKey};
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

const TIMER_WAKE: WakeKey = WakeKey::new(1);

fn poll_timer(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let Some(last) = s.today.last_tick() else {
        return false;
    };
    let now = Local::now();
    tx.wake_at_unix_key(TIMER_WAKE, (now.timestamp() + 1) * 1000);
    if now.timestamp() == last.timestamp() {
        return false;
    }
    if let Err(error) = s.today.follow_clock(s.storage.as_mut(), now) {
        eprintln!("Timer update failed: {error:?}");
        return false;
    }
    tx.instant();
    s.page == Page::Today
}

fn main() {
    rune::App::new(AppSpec {
        poll: Some(poll_timer),
        ..AppSpec::new("TiM", (1000., 600.), init, mainview::view)
    })
    .run()
}
