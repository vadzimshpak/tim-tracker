use crate::core::calendar::next_day_start;
use crate::state::State;
use crate::view::navigation::Page;
use crate::viewmodel::today::ClockReading;
use chrono::{DateTime, Local};
use rune::{Tx, WakeKey};

const TIMER_WAKE: WakeKey = WakeKey::new(1);
const MIDNIGHT_WAKE: WakeKey = WakeKey::new(2);

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    poll_at(s, ClockReading::now(), tx)
}

fn poll_at(s: &mut State, now: ClockReading, tx: &mut Tx) -> bool {
    let date = now.wall.date_naive();
    let date_changed = s.today.update_date(date);
    if date_changed && let Some(next) = next_day_start(date) {
        tx.wake_at_unix_key(MIDNIGHT_WAKE, next.timestamp_millis());
    }
    let refresh_today = date_changed && s.page == Page::Today;
    let Some(last) = s.today.last_tick() else {
        if refresh_today {
            s.refresh_at(now.wall);
        }
        return refresh_today;
    };
    let result = s.today.follow_clock(s.storage.as_mut(), now);
    if !s.today.is_timer_running() {
        cancel(tx);
    } else {
        schedule_next_tick(tx, now.wall);
    }
    if let Err(error) = s.handle_timer_result(result) {
        eprintln!("Timer update failed: {error:?}");

        return true;
    }
    if s.page == Page::Today {
        if date_changed || date != last.date_naive() || !s.today.is_timer_running() {
            s.refresh_at(now.wall);
        } else if let Some(tick) = s.today.last_tick() {
            s.today.entries.tick(tick);
        }
    }
    if s.today.is_timer_running()
        && (now.wall.timestamp() == last.timestamp() || s.page != Page::Today)
    {
        return refresh_today;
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
fn idle_today_wakes_at_local_midnight_even_after_timer_cancellation() {
    use chrono::{Duration, TimeZone};
    use rune::{Env, Runtime, el};

    let midnight = Local.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap();
    let mut now = ClockReading::now();
    now.wall = midnight - Duration::seconds(10);
    let state = State {
        page: Page::Today,
        ..State::default()
    };
    let mut rt = Runtime::new(state, |_, _| el(), (1000., 600.), Env::new(true, 1.));
    rt.set_wall_time(now.wall.into());
    rt.frame(0.);
    rt.update(|s, tx| {
        assert!(poll_at(s, now, tx));
        schedule_next_tick(tx, now.wall);
        cancel(tx);
    });
    rt.frame(0.);
    assert_eq!(rt.wake_deadline(), Some(10.));

    now.wall = midnight;
    // Advance the wall clock independently of Rune's animation clock.
    rt.set_wall_time(midnight.into());
    rt.frame(0.);
    rt.update(|s, tx| {
        assert!(poll_at(s, now, tx));
        assert!(!poll_at(s, now, tx));
        assert!(s.storage.day(midnight.date_naive()).unwrap().is_none());
    });
    rt.frame(0.);
    let next = Local.with_ymd_and_hms(2027, 1, 2, 0, 0, 0).unwrap();
    assert_eq!(rt.wake_deadline(), Some((next - midnight).as_seconds_f64()));

    now.wall = midnight + Duration::days(3);
    rt.update(|s, tx| {
        assert!(poll_at(s, now, tx));
        assert!(!poll_at(s, now, tx));
        assert!(!s.today.is_timer_running());
    });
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
