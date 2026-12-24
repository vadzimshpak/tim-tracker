use crate::state::State;
use crate::storage::sqlite::SqliteStorage;
use crate::view::{mainview, timer};
use rune::AppSpec;

pub fn run() -> Result<(), String> {
    #[cfg(windows)]
    rune::set_app_icon_resource(1);
    #[cfg(not(windows))]
    rune::set_app_icon(include_bytes!(concat!(env!("OUT_DIR"), "/tim.png")).as_slice())?;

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
        ..AppSpec::without_init(timer::APP_NAME, (1000., 600.), mainview::view)
    }
    .with_state(state)
    .on_close_request(|s, tx| {
        if s.defer_close_for_export(tx) {
            rune::CloseResponse::Defer
        } else {
            rune::CloseResponse::Close
        }
    })
    .on_quit_request(|s, tx| {
        if s.defer_close_for_export(tx) {
            rune::QuitResponse::Defer
        } else {
            rune::QuitResponse::Quit
        }
    })
    .run();
    Ok(())
}
