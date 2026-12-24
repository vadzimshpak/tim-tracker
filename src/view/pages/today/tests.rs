use crate::state::State;
use crate::view::navigation::Page;

#[test]
fn periods_fill_remaining_window_height() {
    use rune::{Env, Runtime};

    let viewport = |height| {
        let state = State::on_page(Page::Today);
        let mut rt = Runtime::new(
            state,
            crate::view::mainview::view,
            (1000., height),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.frame(0.02);
        let [_, y, _, h] = rt.presented("timeline_entries-viewport").unwrap().0;
        assert!(
            h > 0. && y + h <= height,
            "viewport at {y} with height {h} in {height}"
        );
        (y, h)
    };
    let (top, small) = viewport(600.);
    let (other_top, large) = viewport(900.);
    assert_eq!(top, other_top);
    assert!((large - small - 300.).abs() < 1.);
}

#[test]
fn starting_timer_reveals_the_new_period_in_a_long_list() {
    use rune::{Env, Runtime};

    let mut state = State::on_page(Page::Today);
    state.select_test_task();
    let start = crate::core::calendar::start_of_day(chrono::Local::now().date_naive()).unwrap();
    for i in 0..12 {
        let at = start + chrono::Duration::seconds(i);
        let id = state.test_storage_mut().start_work_time(None, at).unwrap();
        state
            .test_storage_mut()
            .finish_work_time(id, at + chrono::Duration::seconds(1))
            .unwrap();
    }
    state.refresh();
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 800.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.02);
    let [_, top, _, height] = rt.presented("timeline_entries-viewport").unwrap().0;
    let total = rt.presented("total-today").unwrap().0;
    assert!(total[1] + total[3] < top);
    assert!(
        rt.presented("period-12")
            .is_none_or(|(rect, _)| rect[1] >= top + height)
    );
    rt.click("timeline-play");
    rt.frame(0.1);
    let [_, y, _, h] = rt.presented("period-13").unwrap().0;
    assert_eq!(rt.presented("total-today").unwrap().0, total);
    assert!(y >= top && y + h <= top + height + 0.1);
}

#[test]
fn timer_records_a_period_and_locks_timeline_until_stop() {
    use rune::{Env, Runtime, WheelEvent};

    let mut state = State::on_page(Page::Today);
    state.select_test_task();
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.02);
    let [x, y, w, _] = rt.presented("timeline-play").unwrap().0;
    let [left, top, width, _] = rt.presented("timeline-viewport").unwrap().0;
    assert!(y < top && (x + w - left - width).abs() < 1.);
    assert!(!rt.state.today.is_timer_running());
    rt.click("timeline-play");
    rt.frame(0.1);
    assert!(rt.state.today.is_timer_running());
    assert!(rt.presented("timer-elapsed").is_some());
    assert!(rt.presented("period-1").is_some());
    let active_day = rt.state.test_storage().today().unwrap().unwrap();
    let active = &active_day.work_times()[0];
    assert!(active.is_running());
    assert_eq!(active.task_id(), rt.state.selection.task);
    let selected = rt.state.today.timeline.selected_minute();
    let wheel = WheelEvent::new(0., 48.)
        .at(left + width / 2., top + 60.)
        .notch(true)
        .ticks(Some(1.));
    rt.wheel_event(wheel);
    rt.frame(0.02);
    assert!(rt.pinch_wheel(left + width / 2., top + 60., 48., Some(1.)));
    rt.frame(0.02);
    assert_eq!(rt.state.today.timeline.selected_minute(), selected);
    assert_eq!(rt.state.today.timeline.visible_minutes(), 240);
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.presented("timer-elapsed").is_none());
    let periods_day = rt.state.test_storage().today().unwrap().unwrap();
    let periods = periods_day.work_times();
    assert!(
        periods
            .iter()
            .all(|p| !p.is_running() && p.duration() >= chrono::Duration::seconds(1))
    );
    assert!(rt.pinch_wheel(left + width / 2., top + 60., 48., Some(1.)));
    rt.frame(0.02);
    assert_eq!(rt.state.today.timeline.visible_minutes(), 200);
}

#[test]
fn returning_to_today_preserves_timer_and_timeline() {
    use rune::{Env, Runtime};

    let mut state = State::on_page(Page::Today);
    state.select_test_task();
    state.today.timeline.scroll(2.0);
    state.today.timeline.zoom(2.0);
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.click("timeline-play");
    rt.frame(0.1);
    let selected = rt.state.today.timeline.selected_minute();
    rt.click("projects");
    rt.frame(0.2);
    assert_eq!(rt.state.navigation.page, Page::Projects);
    rt.click("today");
    rt.frame(0.3);
    assert_eq!(rt.state.navigation.page, Page::Today);
    assert!(rt.state.today.is_timer_running());
    assert_eq!(rt.state.today.timeline.selected_minute(), selected);
    assert_eq!(rt.state.today.timeline.visible_minutes(), 120);
}

#[test]
fn play_and_space_require_a_selected_task() {
    use rune::{Env, Key, KeyEvent, Mods, Runtime};
    for keyboard in [false, true] {
        let mut rt = Runtime::new(
            State::on_page(Page::Today),
            crate::view::mainview::view,
            (1000., 600.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.frame(0.1);
        if keyboard {
            rt.key(KeyEvent {
                key: Key::Text(" ".into()),
                mods: Mods::NONE,
            });
        } else {
            rt.click("timeline-play");
        }
        rt.frame(0.2);
        assert!(rt.presented("app-toast").is_some());
        assert!(!rt.state.today.is_timer_running());
        assert!(
            rt.state
                .test_storage()
                .active_work_time()
                .unwrap()
                .is_none()
        );
        assert!(rt.state.test_storage().today().unwrap().is_none());
    }
}

#[test]
fn space_toggles_once_per_press_on_today() {
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    let mut rt = Runtime::new(
        State::default(),
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    let space = || KeyEvent {
        key: Key::Text(" ".into()),
        mods: Mods::NONE,
    };
    rt.frame(0.);
    rt.key(space());
    rt.frame(0.1);
    assert!(!rt.state.today.is_timer_running());

    rt.update(|state, tx| {
        state.navigation.page = Page::Today;
        state.select_test_task();
        tx.instant();
    });
    rt.frame(0.2);
    let mut modified = space();
    modified.mods.shift = true;
    rt.key(modified);
    rt.frame(0.3);
    assert!(!rt.state.today.is_timer_running());

    rt.key(space());
    rt.frame(0.4);
    assert!(rt.state.today.is_timer_running());
    rt.repeat_key(space());
    rt.frame(0.5);
    assert!(rt.state.today.is_timer_running());
    rt.key_up(space());
    rt.key(space());
    rt.frame(0.6);
    assert!(!rt.state.today.is_timer_running());
    let periods_day = rt.state.test_storage().today().unwrap().unwrap();
    let periods = periods_day.work_times();
    assert!(
        periods
            .iter()
            .all(|p| !p.is_running() && p.duration() >= chrono::Duration::seconds(1))
    );
}

#[test]
fn long_period_labels_leave_room_for_centered_timers() {
    use super::components::timeline_entries::TimelineEntries;
    use crate::viewmodel::today::TimelineEntry;
    use chrono::{Duration, TimeZone};
    use rune::{Env, Runtime};

    let mut rt = Runtime::new(
        11_i64,
        |seconds, _| {
            let start = chrono_tz::UTC
                .with_ymd_and_hms(2026, 1, 1, 9, 0, 0)
                .unwrap();
            let duration = Duration::seconds(*seconds);
            TimelineEntries::render(
                &[TimelineEntry {
                    id: crate::model::WorkTimeId(1),
                    task_id: None,
                    parents: Some(
                        [
                            "Workspace with a very long name",
                            "Project with a very long name",
                        ]
                        .map(String::from),
                    ),
                    title: "A task with a title that cannot fit in the available space".into(),
                    start,
                    end: start + duration,
                    running: true,
                    duration,
                    hourly_rate: Default::default(),
                    earnings: crate::model::Money::ZERO_USD,
                }],
                &{
                    let mut summary = crate::core::statistics::WorkSummary::default();
                    summary.duration = duration;
                    summary
                },
                true,
            )
        },
        (440., 320.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    let [_, top, _, height] = rt.presented("total-today").unwrap().0;
    assert!(height > 0.);
    assert!(top + height <= rt.presented("period-1").unwrap().0[1]);
    let [x, _, width, _] = rt.presented("total-today-USD").unwrap().0;
    assert!(width > 0. && x + width <= 440.);
    let total_time = rt.presented("total-today-duration").unwrap().0;
    assert!(total_time[2] > 0. && total_time[0] + total_time[2] < x);
    let range = rt.presented("period-range-1").unwrap().0;
    for key in ["period-path-1", "period-title-1"] {
        let [left, _, width, _] = rt.presented(key).unwrap().0;
        assert!(
            width > 0. && left + width < range[0],
            "{key} overlaps the time range"
        );
    }
    let duration = rt.presented("period-duration-1").unwrap().0;
    assert!(range[1] + range[3] <= duration[1]);
    let center = |rect: [f32; 4]| rect[0] + rect[2] / 2.;
    assert!((center(range) - center(duration)).abs() < 1.);
    rt.update(|seconds, tx| {
        *seconds = 58;
        tx.instant();
    });
    rt.frame(1.);
    assert_eq!(rt.presented("total-today-duration").unwrap().0, total_time);
    assert_eq!(rt.presented("period-range-1").unwrap().0, range);
    assert_eq!(rt.presented("period-duration-1").unwrap().0, duration);
}

fn start_with_storage(storage: crate::storage::memory::MemoryStorage) -> rune::Runtime<State> {
    let mut state = State::unloaded(Box::new(storage));
    state.select_test_task();
    state.navigation.page = Page::Today;
    let mut rt = rune::Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        rune::Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.02);
    rt.click("timeline-play");
    rt.frame(0.1);
    assert!(rt.state.today.is_timer_running());
    rt
}

#[test]
fn failed_entries_load_keeps_stop_and_keyboard_available() {
    use crate::storage::memory::MemoryStorage;
    use rune::{Key, KeyEvent, Mods};
    for keyboard in [false, true] {
        let mut rt = start_with_storage(MemoryStorage::failing_next_entries_load());
        for key in [
            "timer-elapsed",
            "timeline-play",
            "timeline-viewport",
            "retry-load",
        ] {
            assert!(rt.presented(key).is_some(), "{key}");
        }
        assert!(rt.presented("total-today").is_none());
        if keyboard {
            rt.key(KeyEvent {
                key: Key::Text(" ".into()),
                mods: Mods::NONE,
            });
        } else {
            rt.click("timeline-play");
        }
        rt.frame(0.2);
        assert!(!rt.state.today.is_timer_running());
        assert!(
            rt.state
                .test_storage()
                .active_work_time()
                .unwrap()
                .is_none()
        );
        assert!(rt.presented("total-today").is_some());
        assert!(rt.key_warnings().unwrap().is_empty());
    }
}

#[test]
fn retry_reloads_entries_without_restarting_timer() {
    let mut rt =
        start_with_storage(crate::storage::memory::MemoryStorage::failing_next_entries_load());
    let active = rt.state.test_storage().active_work_time().unwrap().unwrap();
    rt.click("retry-load");
    rt.frame(0.2);
    assert!(rt.presented("retry-load").is_none());
    assert!(rt.presented("period-1").is_some());
    assert!(rt.state.today.is_timer_running());
    assert_eq!(
        rt.state
            .test_storage()
            .active_work_time()
            .unwrap()
            .unwrap()
            .id,
        active.id
    );
}

#[test]
fn failed_stop_keeps_timer_running_until_retry_succeeds() {
    let mut rt = start_with_storage(crate::storage::memory::MemoryStorage::failing_next_stop());
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(rt.state.today.is_timer_running());
    assert!(
        rt.state
            .test_storage()
            .active_work_time()
            .unwrap()
            .is_some()
    );
    assert!(rt.presented("app-toast").is_some());
    rt.click("timeline-play");
    rt.frame(0.3);
    assert!(!rt.state.today.is_timer_running());
    assert!(
        rt.state
            .test_storage()
            .active_work_time()
            .unwrap()
            .is_none()
    );
}
