mod tray;

use crate::state::State;
use crate::storage::sqlite::SqliteStorage;
use crate::view::{mainview, timer};
use crate::viewmodel::today::ClockReading;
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
    let app = AppSpec {
        poll: Some(timer::poll),
        ..AppSpec::without_init(timer::APP_NAME, (1000., 600.), mainview::view)
    }
    .with_state(state)
    .on_quit_request(quit);
    let tray = tray::install(app.handle());
    if tray.is_some() {
        app.keep_running().run();
    } else {
        app.run();
    }
    Ok(())
}

fn quit(state: &mut State, tx: &mut rune::Tx) -> rune::QuitResponse {
    if state.stop_timer(ClockReading::now()).is_err() || state.defer_close_for_export(tx) {
        return rune::QuitResponse::Defer;
    }
    rune::QuitResponse::Quit
}

#[test]
fn quitting_saves_the_last_seconds_of_the_running_period() {
    let mut state = State::default();
    state.select_test_task();
    let mut start = ClockReading::now();
    start.wall -= chrono::Duration::seconds(10);
    start.monotonic -= std::time::Duration::from_secs(10);
    state.toggle_timer(start).unwrap();
    let mut runtime = rune::Runtime::new(
        state,
        |_, _| rune::el(),
        (800., 600.),
        rune::Env::new(true, 1.),
    );
    runtime.update(|state, tx| {
        assert!(matches!(quit(state, tx), rune::QuitResponse::Quit));
        assert!(!state.today.is_timer_running());
        assert!(state.test_storage().active_work_time().unwrap().is_none());
    });
}
