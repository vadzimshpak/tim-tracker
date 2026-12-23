use crate::state::State;
use crate::storage::sqlite::SqliteStorage;
use crate::view::{mainview, timer};
use rune::AppSpec;

pub fn run() -> Result<(), String> {
    let storage = SqliteStorage::open_default()?;
    let recovered = storage.recovered_timer;
    let mut state = State::with_storage(Box::new(storage));
    if recovered {
        state.notice = Some(crate::view::components::toast::Notice::new(
            "Timer stopped",
            "Tracking ended at the last saved time. Start the timer to continue.",
        ));
    }
    mainview::install_icons();
    AppSpec {
        poll: Some(timer::poll),
        ..AppSpec::without_init("TiM", (1000., 600.), mainview::view)
    }
    .with_state(state)
    .run();
    Ok(())
}
