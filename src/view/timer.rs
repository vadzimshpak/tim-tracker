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
    let settings = s.settings();
    let Some(day) = settings.day(now.wall.to_utc()) else {
        return false;
    };
    let date_changed = s.today.update_day(day);
    if date_changed {
        let next = day.end;
        tx.wake_at_unix_key(MIDNIGHT_WAKE, next.timestamp_millis());
    }
    let redraw_on_midnight =
        date_changed && matches!(s.navigation.page, Page::Settings | Page::Dashboard);
    let refresh_today = date_changed && s.navigation.page == Page::Today;
    let Some(last) = s.today.last_tick() else {
        if refresh_today {
            s.refresh_at(now.wall);
        }
        return refresh_today || redraw_on_midnight;
    };
    let result = s.follow_clock(now);
    if !s.today.is_timer_running() {
        cancel(tx);
    } else {
        schedule_next_tick(tx, now.wall);
    }
    if let Err(error) = result {
        eprintln!("Timer update failed: {error:?}");

        return true;
    }
    if s.navigation.page == Page::Today {
        if date_changed || last.to_utc() < day.start || !s.today.is_timer_running() {
            s.refresh_at(now.wall);
        } else {
            s.today.tick_entries();
        }
    }
    if s.today.is_timer_running()
        && (now.wall.timestamp() == last.timestamp() || s.navigation.page != Page::Today)
    {
        return refresh_today || redraw_on_midnight;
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
    let state = State::on_page(Page::Today);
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
        assert!(
            s.test_storage()
                .day(midnight.date_naive())
                .unwrap()
                .is_none()
        );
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
    state.toggle_timer(start).unwrap();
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
