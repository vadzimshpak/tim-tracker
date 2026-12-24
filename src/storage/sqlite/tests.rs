use super::SqliteStorage;
use crate::core::storage::Storage;
use chrono::{Duration, Local, TimeZone};
use std::path::PathBuf;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "tim-test-{}-{}",
            std::process::id(),
            std::thread::current()
                .name()
                .unwrap_or("db")
                .replace(':', "_")
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn open(&self) -> SqliteStorage {
        SqliteStorage::open(self.0.join("tim.sqlite3")).unwrap()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("tim.sqlite3"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn clear_database_rolls_back_on_error_and_reopens_as_empty() {
    use crate::model::{Currency, CurrencyDisplay, Settings};
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let at = Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let done = store.create_task(p, "Archived").unwrap();
    let task = store.create_task(p, "Active").unwrap();
    let first = store.start_work_time(Some(done), at).unwrap();
    store
        .complete_task(done, at + Duration::minutes(1))
        .unwrap();
    let active = store
        .start_work_time(Some(task), at + Duration::minutes(2))
        .unwrap();
    store
        .save_exchange_rates(crate::core::exchange::sample_rates())
        .unwrap();
    store
        .set_currency_display(CurrencyDisplay::unified(Currency::Eur))
        .unwrap();
    let settings = store.settings();
    store
        .db
        .execute_batch(
            "CREATE TRIGGER reject_clear BEFORE DELETE ON settings
        BEGIN SELECT RAISE(ABORT,'test rollback'); END;",
        )
        .unwrap();
    assert!(store.clear_database().is_err());
    assert_eq!(store.active_work_time().unwrap().unwrap().id, active);
    assert_eq!(store.settings(), settings);
    assert!(store.exchange_rates().is_some());
    assert!(store.task(done).unwrap().unwrap().is_completed());
    store.db.execute_batch("DROP TRIGGER reject_clear").unwrap();
    store.clear_database().unwrap();
    assert_eq!(store.settings(), Settings::default());
    assert!(store.exchange_rates().is_none());
    drop(store);
    let mut store = dir.open();
    assert!(!store.recovered_timer);
    assert!(store.workspaces().unwrap().is_empty());
    assert!(store.project(p).unwrap().is_none());
    assert!(store.task(done).unwrap().is_none());
    assert!(store.task(task).unwrap().is_none());
    assert!(store.day(at.date_naive()).unwrap().is_none());
    assert!(store.active_work_time().unwrap().is_none());
    assert!(store.exchange_rates().is_none());
    assert_eq!(store.settings(), Settings::default());
    let workspace = store.create_workspace("New").unwrap();
    let project = store.create_project(workspace, "New").unwrap();
    let task = store.create_task(project, "New").unwrap();
    assert_eq!(store.start_work_time(Some(task), at).unwrap(), first);
}

#[test]
fn currency_preferences_and_rates_survive_timezone_changes_and_restart() {
    use crate::model::{Currency, CurrencyDisplay};
    let dir = TestDirectory::new();
    let mut store = dir.open();
    assert_eq!(
        store.settings().currency_display,
        CurrencyDisplay::default()
    );
    let mode = CurrencyDisplay::unified(Currency::Pln);
    store.set_currency_display(mode).unwrap();
    let rates = crate::core::exchange::sample_rates();
    let at = rates.fetched_at;
    store.save_exchange_rates(rates).unwrap();
    store.change_timezone(chrono_tz::Asia::Tokyo, at).unwrap();
    drop(store);
    let store = dir.open();
    assert_eq!(store.settings().currency_display, mode);
    let rates = store.exchange_rates().unwrap();
    assert_eq!(rates.fetched_at, at);
    assert_eq!(rates.date(Currency::Pln), Some(at.date_naive()));
    assert_eq!(rates.quote(Currency::Pln), rust_decimal::Decimal::from(4));
}

#[test]
fn legacy_currency_is_kept_when_restarting_in_separate_mode() {
    use crate::model::{Currency, CurrencyDisplay};
    let dir = TestDirectory::new();
    let store = dir.open();
    store
        .db
        .execute(
            "INSERT INTO settings(key,value) VALUES ('currency_display','EUR')",
            [],
        )
        .unwrap();
    drop(store);
    let mut store = dir.open();
    let legacy = store.settings().currency_display;
    assert_eq!(legacy.target(), Some(Currency::Eur));
    let separate = CurrencyDisplay {
        unified: false,
        ..legacy
    };
    store.set_currency_display(separate).unwrap();
    drop(store);
    assert_eq!(dir.open().settings().currency_display, separate);
}

#[test]
fn older_quote_cannot_replace_the_saved_snapshot() {
    use crate::{
        core::{exchange::sample_rates, storage::StorageError},
        model::Currency,
    };
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let rates = sample_rates();
    let at = rates.fetched_at;
    let dates = Currency::ALL
        .into_iter()
        .filter(|c| *c != Currency::Usd)
        .map(|c| {
            let day = if c == Currency::Eur {
                at.date_naive().pred_opt().unwrap()
            } else {
                at.date_naive()
            };
            (c, day)
        })
        .collect();
    store.save_exchange_rates(rates).unwrap();
    let older = sample_rates().with_dates(dates).unwrap();
    assert_eq!(
        store.save_exchange_rates(older),
        Err(StorageError::OlderExchangeRates)
    );
    drop(store);
    let store = dir.open();
    assert_eq!(store.exchange_rates().unwrap().fetched_at, at);
    assert_eq!(
        store.exchange_rates().unwrap().date(Currency::Eur),
        Some(at.date_naive())
    );
}

#[test]
fn reopening_preserves_archive_and_work_history() {
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let settings = store.settings();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    let at = Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    let id = store.start_work_time(Some(t), at).unwrap();
    store.complete_task(t, at + Duration::minutes(3)).unwrap();
    drop(store);
    let store = dir.open();
    assert_eq!(settings, store.settings());
    assert_eq!(
        store.task_path(t).unwrap().unwrap(),
        ["Work", "Project", "Task"]
    );
    let completed = (at + Duration::minutes(3)).to_utc();
    assert_eq!(
        store.task(t).unwrap().unwrap().status,
        crate::model::TaskStatus::Completed {
            at: completed,
            day: settings.day(completed).unwrap().date,
        }
    );
    let day = store.day(at.date_naive()).unwrap().unwrap();
    assert_eq!(day.work_times()[0].id, id);
    assert_eq!(day.work_times()[0].duration(), Duration::minutes(3));
}

#[test]
fn a_restart_stops_at_the_last_confirmed_tick_even_across_midnight() {
    use crate::viewmodel::today::{ClockReading, TodayViewModel};
    use std::time::Instant;
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let mut vm = TodayViewModel::default();
    let start = Local.with_ymd_and_hms(2026, 1, 1, 23, 59, 57).unwrap();
    let monotonic = Instant::now();
    vm.toggle_timer(
        &mut store,
        None,
        ClockReading {
            wall: start,
            monotonic,
        },
    )
    .unwrap();
    for seconds in [1, 5, 7] {
        let elapsed = Duration::seconds(seconds);
        vm.follow_clock(
            &mut store,
            ClockReading {
                wall: start + elapsed,
                monotonic: monotonic + elapsed.to_std().unwrap(),
            },
        )
        .unwrap();
    }
    drop(store);
    let store = dir.open();
    assert!(store.recovered_timer);
    assert!(store.active_work_time().unwrap().is_none());
    let first = store.day(start.date_naive()).unwrap().unwrap();
    assert_eq!(first.work_times()[0].duration(), Duration::seconds(3));
    // The tick at 5 seconds crossed midnight. The later UI tick was not persisted.
    let end = start + Duration::seconds(5);
    let second = store.day(end.date_naive()).unwrap().unwrap();
    assert_eq!(second.work_times()[0].ended_at(), Some(end.to_utc()));
    assert_eq!(second.work_times()[0].duration(), Duration::seconds(2));
    drop(store);
    assert!(!dir.open().recovered_timer);
}

#[test]
fn a_second_instance_cannot_recover_a_live_timer() {
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let start = Local::now();
    let id = store.start_work_time(None, start).unwrap();
    assert!(SqliteStorage::open(dir.0.join("tim.sqlite3")).is_err());
    assert_eq!(store.active_work_time().unwrap().unwrap().id, id);
    drop(store);
    let store = dir.open();
    assert!(store.active_work_time().unwrap().is_none());
    assert!(
        store
            .day(start.date_naive())
            .unwrap()
            .unwrap()
            .work_times()
            .is_empty()
    );
}

#[test]
fn failed_midnight_checkpoint_preserves_previous_saved_tick() {
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let start = Local.with_ymd_and_hms(2026, 1, 1, 23, 59, 50).unwrap();
    let id = store.start_work_time(None, start).unwrap();
    let confirmed = start + Duration::seconds(5);
    store.checkpoint_work_time(id, confirmed).unwrap();
    store
        .db
        .execute_batch(
            "CREATE TEMP TRIGGER fail_tick BEFORE UPDATE OF confirmed ON periods
         WHEN NEW.ended IS NULL BEGIN SELECT RAISE(ABORT,'test'); END;",
        )
        .unwrap();
    let tomorrow = start + Duration::seconds(12);
    assert!(store.checkpoint_work_time(id, tomorrow).is_err());
    drop(store);
    let store = dir.open();
    let day = store.day(start.date_naive()).unwrap().unwrap();
    assert_eq!(day.work_times()[0].ended_at(), Some(confirmed.to_utc()));
    assert!(store.day(tomorrow.date_naive()).unwrap().is_none());
}

#[test]
fn eight_hours_of_second_ticks_write_480_checkpoints_and_stop_immediately() {
    use crate::viewmodel::today::{ClockReading, TodayViewModel};
    use std::time::Instant;

    let mut store = SqliteStorage::open(":memory:").unwrap();
    let mut vm = TodayViewModel::default();
    let start = Local.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).unwrap();
    let monotonic = Instant::now();
    let clock = |seconds| ClockReading {
        wall: start + Duration::seconds(seconds),
        monotonic: monotonic + std::time::Duration::from_secs(seconds as u64),
    };
    vm.toggle_timer(&mut store, None, clock(0)).unwrap();
    let initial = store.db.total_changes();
    for seconds in 1..=8 * 3600 {
        vm.follow_clock(&mut store, clock(seconds)).unwrap();
        assert_eq!(vm.elapsed(), Some(Duration::seconds(seconds)));
        assert_eq!(store.db.total_changes() - initial, seconds as u64 / 60);
    }
    assert_eq!(store.db.total_changes() - initial, 480);
    let stop = clock(8 * 3600 + 17);
    vm.stop_timer(&mut store, stop).unwrap();
    let day = store.day(start.date_naive()).unwrap().unwrap();
    assert_eq!(day.work_times()[0].ended_at(), Some(stop.wall.to_utc()));
}

#[test]
fn berlin_fall_back_uses_real_duration_and_keeps_history_after_reopening() {
    use crate::viewmodel::today::{ClockReading, TimelineEntriesViewModel, TodayViewModel};
    use chrono::Utc;
    let dir = TestDirectory::new();
    let mut store = dir.open();
    store.settings.timezone = chrono_tz::Europe::Berlin;
    let start = Utc.with_ymd_and_hms(2026, 10, 25, 0, 50, 0).unwrap();
    let wall = start.with_timezone(&Local);
    let monotonic = std::time::Instant::now();
    let mut vm = TodayViewModel::default();
    vm.toggle_timer(&mut store, None, ClockReading { wall, monotonic })
        .unwrap();
    let end = wall + Duration::minutes(20);
    vm.follow_clock(
        &mut store,
        ClockReading {
            wall: end,
            monotonic: monotonic + std::time::Duration::from_secs(1200),
        },
    )
    .unwrap();
    assert!(vm.is_timer_running());
    let entries = TimelineEntriesViewModel::load(&store, end).unwrap();
    let row = &entries.items[0];
    assert_eq!(row.start.format("%H:%M").to_string(), "02:50");
    assert_eq!(row.end.format("%H:%M").to_string(), "02:10");
    assert_eq!(
        vm.timeline.second_at(row.end.to_utc()) - vm.timeline.second_at(row.start.to_utc()),
        1200
    );
    assert_eq!(entries.summary.duration, Duration::minutes(20));
    drop(store);
    let mut store = dir.open();
    store.settings.timezone = chrono_tz::America::New_York;
    let day = store.day(start.date_naive()).unwrap().unwrap();
    assert_eq!(day.span.zone, chrono_tz::Europe::Berlin);
    assert_eq!(day.work_times()[0].duration(), Duration::minutes(20));
}

#[test]
fn split_follows_working_midnight_in_a_zone_with_a_fractional_offset() {
    let mut store = SqliteStorage::open(":memory:").unwrap();
    let zone = chrono_tz::Asia::Kathmandu;
    store.settings.timezone = zone;
    let midnight = zone.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap();
    let at = midnight.with_timezone(&Local);
    let id = store
        .start_work_time(None, at - Duration::seconds(11))
        .unwrap();
    store
        .finish_work_time(id, at + Duration::seconds(7))
        .unwrap();
    let date = midnight.date_naive();
    let before = store.day(date.pred_opt().unwrap()).unwrap().unwrap();
    let after = store.day(date).unwrap().unwrap();
    assert_eq!(before.work_times()[0].duration(), Duration::seconds(11));
    assert_eq!(after.work_times()[0].duration(), Duration::seconds(7));
    assert_eq!(after.work_times()[0].started_at(), midnight.to_utc());
}

#[test]
fn pending_eastward_change_survives_restart_and_preserves_prior_days() {
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let now = chrono::Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, now).unwrap();
    let old = store.settings().day(now).unwrap();
    let at = now.with_timezone(&Local);
    let id = store.start_work_time(None, at).unwrap();
    store
        .finish_work_time(id, at + Duration::minutes(2))
        .unwrap();
    store
        .change_timezone(chrono_tz::Asia::Tokyo, now + Duration::hours(1))
        .unwrap();
    drop(store);
    let store = dir.open();
    assert_eq!(
        store.settings().day(old.end - Duration::seconds(1)),
        Some(old)
    );
    let next = store.settings().day(old.end).unwrap();
    assert_eq!(next.zone, chrono_tz::Asia::Tokyo);
    assert_eq!(next.start, old.end);
    assert_eq!(next.end - next.start, Duration::hours(15));
    assert_eq!(store.day(old.date).unwrap().unwrap().span, old);
}

#[test]
fn version_three_without_starts_at_keeps_history_and_allows_timer_restart() {
    let dir = TestDirectory::new();
    let at = Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    let mut store = dir.open();
    let first = store.start_work_time(None, at).unwrap();
    store
        .finish_work_time(first, at + Duration::minutes(1))
        .unwrap();
    store
        .db
        .execute_batch("ALTER TABLE workdays DROP COLUMN starts_at; PRAGMA user_version=3;")
        .unwrap();
    drop(store);

    let mut store = dir.open();
    let second = store
        .start_work_time(None, at + Duration::minutes(2))
        .unwrap();
    store
        .finish_work_time(second, at + Duration::minutes(5))
        .unwrap();
    drop(store);

    let store = dir.open();
    let day = store.day(at.date_naive()).unwrap().unwrap();
    let rows = day.work_times();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, first);
    assert_eq!(rows[0].duration(), Duration::minutes(1));
    assert_eq!(rows[1].duration(), Duration::minutes(3));
}
