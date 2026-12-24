use crate::state::State;
use crate::view::navigation::Page;
use crate::viewmodel::today::ClockReading;
use chrono::{DateTime, Local};
use rune::{Tx, WakeKey};

const TIMER_WAKE: WakeKey = WakeKey::new(1);
const MIDNIGHT_WAKE: WakeKey = WakeKey::new(2);

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let exported = s.poll_export(tx);
    let rates_changed = s.poll_rates(tx);
    let updated = poll_at(s, ClockReading::now(), tx);
    if let Some(title) = changed_title(s) {
        tx.set_title(title);
        return true;
    }
    updated || exported || rates_changed
}

pub(crate) const APP_NAME: &str = "TiM";

fn changed_title(state: &mut State) -> Option<String> {
    let earnings = match state.active_earnings() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Failed to load timer earnings: {error:?}");
            return None;
        }
    };
    if state.title_earnings == earnings {
        return None;
    }
    state.title_earnings = earnings;
    Some(match earnings {
        Some(amount) => format!(
            "{APP_NAME} · {}{:.2}",
            amount.currency().symbol(),
            amount.amount()
        ),
        None => APP_NAME.to_owned(),
    })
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
    let tracks_time = matches!(
        s.navigation.page,
        Page::Today | Page::Dashboard | Page::Reports
    );
    let midnight_redraw = date_changed && (tracks_time || s.navigation.page == Page::Settings);
    let Some(last) = s.today.last_tick() else {
        if date_changed
            && tracks_time
            && (s.navigation.page != Page::Dashboard || s.dashboard.loaded_day != Some(day.date))
        {
            s.refresh_at(now.wall);
        }
        return midnight_redraw;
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
    if tracks_time && (date_changed || last.to_utc() < day.start || !s.today.is_timer_running()) {
        s.refresh_at(now.wall);
    } else if let Some(current) = s.today.last_tick() {
        if !tracks_time || current.timestamp() == last.timestamp() {
            return midnight_redraw;
        }
        match s.navigation.page {
            Page::Today => s.today.tick_entries(),
            Page::Dashboard => s.dashboard.tick(current.to_utc()),
            _ => return midnight_redraw,
        }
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
fn title_tracks_only_the_running_period_even_when_viewing_history() {
    let mut state = State::default();
    state.select_test_task();
    let mut clock = ClockReading::now();
    state
        .test_storage_mut()
        .change_timezone(chrono_tz::UTC, clock.wall.to_utc())
        .unwrap();
    clock.wall = chrono::DateTime::parse_from_rfc3339("2027-01-01T23:59:42Z")
        .unwrap()
        .with_timezone(&Local);
    assert_eq!(changed_title(&mut state), None);
    state.toggle_timer(clock).unwrap();
    assert_eq!(changed_title(&mut state).as_deref(), Some("TiM · $0.00"));
    state.show_day(clock.wall.to_utc().date_naive() - chrono::Duration::days(1));
    for (seconds, expected) in [(9, "TiM · $0.05"), (9, "TiM · $0.00"), (18, "TiM · $0.10")] {
        clock.wall += chrono::Duration::seconds(seconds);
        clock.monotonic += std::time::Duration::from_secs(seconds as u64);
        state.follow_clock(clock).unwrap();
        assert_eq!(changed_title(&mut state).as_deref(), Some(expected));
        assert_eq!(changed_title(&mut state), None);
    }
    state.toggle_timer(clock).unwrap();
    assert_eq!(changed_title(&mut state).as_deref(), Some("TiM"));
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
    state.select_test_task();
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

#[test]
fn dashboard_updates_active_earnings_and_splits_at_midnight() {
    use crate::viewmodel::LoadState;
    use chrono::{Duration, TimeZone};
    use rune::{Env, Runtime, el};
    let mut state = State::default();
    let midnight = chrono::Utc.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap();
    let mut clock = ClockReading::now();
    clock.wall = (midnight - Duration::seconds(60)).with_timezone(&Local);
    let store = state.test_storage_mut();
    store
        .change_timezone(chrono_tz::UTC, clock.wall.to_utc())
        .unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    state.selection.task = Some(store.create_task(p, "Task").unwrap());
    state.toggle_timer(clock).unwrap();
    let mut rt = Runtime::new(state, |_, _| el(), (800., 600.), Env::new(true, 1.));
    rt.frame(0.);
    rt.update(|s, tx| assert!(poll_at(s, clock, tx)));
    for (seconds, cents) in [(18, 10), (18, 20), (24, 33), (18, 43)] {
        clock.wall += Duration::seconds(seconds);
        clock.monotonic += std::time::Duration::from_secs(seconds as u64);
        rt.update(|s, tx| assert!(poll_at(s, clock, tx)));
        let vm = &rt.state.dashboard;
        let LoadState::Ready(stats) = &vm.data else {
            panic!("expected dashboard data")
        };
        assert_eq!(vm.metrics(stats).0, rust_decimal::Decimal::new(cents, 2));
        assert_eq!(stats.last().unwrap().date, clock.wall.to_utc().date_naive());
    }
    rt.state.toggle_timer(clock).unwrap();
    let vm = &rt.state.dashboard;
    let LoadState::Ready(stats) = &vm.data else {
        panic!("expected dashboard data")
    };
    assert_eq!(vm.metrics(stats).0, rust_decimal::Decimal::new(43, 2));
}
