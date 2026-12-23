use crate::state::State;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::today::ClockReading;
use chrono::{DateTime, Local};
use rune::{Tx, WakeKey};

const TIMER_WAKE: WakeKey = WakeKey::new(1);

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let Some(last) = s.today.last_tick() else {
        return false;
    };
    let now = ClockReading::now();
    let result = s.today.follow_clock(s.storage.as_mut(), now);
    if !s.today.is_timer_running() {
        cancel(tx);
    } else {
        schedule_next_tick(tx, now.wall);
    }
    if let Err(error) = s.handle_timer_result(result) {
        eprintln!("Timer update failed: {error:?}");
        s.notice = Some(Notice::new(
            "Timer update failed",
            "Check the system clock and try again.",
        ));
        return true;
    }
    if s.today.is_timer_running()
        && (now.wall.timestamp() == last.timestamp() || s.page != Page::Today)
    {
        return false;
    }
    tx.instant();
    true
}

pub(super) fn schedule_next_tick(tx: &mut Tx, now: DateTime<Local>) {
    let delay = 1000 - u64::from(now.timestamp_subsec_millis());
    tx.wake_after_key(TIMER_WAKE, std::time::Duration::from_millis(delay));
}

pub(super) fn cancel(tx: &mut Tx) {
    tx.cancel_wake(TIMER_WAKE);
}

#[test]
fn polling_after_clock_change_shows_notice_outside_today() {
    use rune::{Env, Runtime};

    let mut state = State::default();
    let mut start = ClockReading::now();
    start.wall -= chrono::Duration::hours(1);
    state
        .today
        .toggle_timer(state.storage.as_mut(), None, start)
        .unwrap();
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.update(|s, tx| assert!(poll(s, 0., tx)));
    rt.frame(0.1);
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.presented("app-toast").is_some());
}
