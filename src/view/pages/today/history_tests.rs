use crate::{
    state::State,
    view::navigation::Page,
    viewmodel::{LoadState, today::ClockReading},
};
use chrono::{Duration, Local, TimeZone, Utc};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

fn runtime(state: State) -> Runtime<State> {
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.1);
    rt
}

#[test]
fn timeline_link_reveals_exact_task_without_switching_running_timer() {
    let mut state = State::default();
    state.select_test_task();
    let selected = state.selection.task;
    let now = ClockReading::now();
    let store = state.test_storage_mut();
    let workspace = store.create_workspace("Second").unwrap();
    let project = store.create_project(workspace, "Project").unwrap();
    for _ in 0..25 {
        store.create_task(project, "Same name").unwrap();
    }
    let task = store.create_task(project, "Same name").unwrap();
    let at = now.wall - Duration::days(2);
    let period = store.start_work_time(Some(task), at).unwrap();
    store
        .finish_work_time(period, at + Duration::seconds(2))
        .unwrap();
    let date = store.settings().day(at.to_utc()).unwrap().date;
    state.toggle_timer(now).unwrap();
    state.show_day(date);
    let mut rt = runtime(state);
    rt.click(&format!("period-{}", period.0));
    rt.frame(0.3);
    rt.settle_all();
    rt.frame(1.);
    assert_eq!(rt.state.navigation.page, Page::Projects);
    assert_eq!(rt.state.selection.task, selected);
    assert_eq!(rt.state.today.running_task(), selected);
    let [_, y, _, h] = rt.presented(&format!("task-{}", task.0)).unwrap().0;
    assert!(y > 0. && y + h <= 650., "task at {y} with height {h}");
    rt.click(&format!("rename-task-{}", task.0));
    rt.frame(1.2);
    assert!(rt.presented("rename-input").is_some());
}

#[test]
fn timeline_link_opens_completed_tasks_in_archive_and_ignores_unassigned_time() {
    let mut state = State::default();
    state.select_test_task();
    let task = state.selection.task.unwrap();
    let store = state.test_storage_mut();
    let day = store.settings().day(Utc::now()).unwrap();
    let at = (day.start + Duration::minutes(1)).with_timezone(&Local);
    let unassigned = store.start_work_time(None, at).unwrap();
    store
        .finish_work_time(unassigned, at + Duration::seconds(5))
        .unwrap();
    let period = store
        .start_work_time(Some(task), at + Duration::seconds(10))
        .unwrap();
    state
        .complete_task(
            task,
            ClockReading {
                wall: at + Duration::seconds(20),
                ..ClockReading::now()
            },
        )
        .unwrap();
    state.show_day(day.date);
    let mut rt = runtime(state);
    rt.click(&format!("period-{}", unassigned.0));
    rt.frame(0.3);
    assert_eq!(rt.state.navigation.page, Page::Today);
    rt.click(&format!("period-{}", period.0));
    rt.frame(0.5);
    assert_eq!(rt.state.navigation.page, Page::Projects);
    assert!(
        rt.presented(&format!("completed-task-{}", task.0))
            .is_some()
    );
    assert_eq!(rt.state.selection.task, None);
}

fn open_calendar(rt: &mut Runtime<State>) {
    rt.pointer_move(0., 0.);
    rt.frame(0.1);
    let [x, y, w, h] = rt.presented("day-chevron").unwrap().0;
    rt.pointer_move(x + w / 2., y + h / 2.);
    rt.frame(0.2);
    rt.frame(0.2);
    let [left, top, width, _] = rt.presented("day-grid").unwrap().0;
    rt.pointer_move(left + width / 2., top + 6.);
    rt.frame(0.1);
    assert!(rt.presented("calendar-today").is_some());
}

#[test]
fn long_date_can_extend_beyond_the_calendar_width() {
    let mut state = State::default();
    state.show_day(chrono::NaiveDate::from_ymd_opt(2024, 9, 25).unwrap());
    let mut rt = runtime(state);
    let [x, _, width, _] = rt.presented("today-date").unwrap().0;
    let [button, _, _, _] = rt.presented("timeline-play").unwrap().0;
    assert!(width > 258. && x + width <= button, "date width {width}");
    open_calendar(&mut rt);
}

#[test]
fn daily_chart_opens_history_and_calendar_selects_empty_days() {
    let mut state = State::default();
    let today = state.settings().day(Utc::now()).unwrap();
    let yesterday = today.date.pred_opt().unwrap();
    let at = (today.start - Duration::hours(2)).with_timezone(&Local);
    let store = state.test_storage_mut();
    let id = store.start_work_time(None, at).unwrap();
    store
        .finish_work_time(id, at + Duration::minutes(20))
        .unwrap();
    state.refresh();
    let mut rt = runtime(state);
    rt.click(&format!("open-day-{yesterday}"));
    rt.frame(0.3);
    assert_eq!(rt.state.navigation.page, Page::Today);
    assert_eq!(rt.state.today.history, Some(yesterday));
    let LoadState::Ready(entries) = &rt.state.today.entries else {
        panic!()
    };
    assert_eq!(entries.summary.duration, Duration::minutes(20));
    rt.key(KeyEvent {
        key: Key::Text(" ".into()),
        mods: Mods::NONE,
    });
    rt.frame(0.1);
    assert!(!rt.state.today.is_timer_running());
    open_calendar(&mut rt);
    assert!(rt.presented(&format!("activity-{yesterday}")).is_some());
    rt.click("prev-month");
    rt.frame(0.2);
    let previous = rt.state.today.calendar.as_ref().unwrap().month;
    assert!(previous < yesterday);
    assert!(rt.presented(&format!("activity-{previous}")).is_none());
    rt.click(&format!("day-{previous}"));
    rt.frame(0.2);
    assert_eq!(rt.state.today.history, Some(previous));
    let LoadState::Ready(entries) = &rt.state.today.entries else {
        panic!()
    };
    assert!(entries.items.is_empty());
    open_calendar(&mut rt);
    rt.click("calendar-today");
    rt.frame(0.2);
    assert_eq!(rt.state.today.history, None);
    assert!(rt.key_warnings().unwrap().is_empty());
}

#[test]
fn clock_and_stop_leave_the_viewed_day_unchanged() {
    let mut state = State::on_page(Page::Today);
    let mut now = ClockReading::now();
    now.wall -= Duration::seconds(3);
    state.select_test_task();
    state.toggle_timer(now).unwrap();
    let past = state.settings().day(now.wall.to_utc()).unwrap().date - Duration::days(2);
    state.show_day(past);
    now.wall += Duration::seconds(1);
    now.monotonic += std::time::Duration::from_secs(1);
    state.follow_clock(now).unwrap();
    assert_eq!(state.today.timeline.day.unwrap().date, past);
    let mut rt = runtime(state);
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(!rt.state.today.is_timer_running());
    assert_eq!(rt.state.today.timeline.day.unwrap().date, past);
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(!rt.state.today.is_timer_running());
}

#[test]
fn calendar_marks_tasks_without_periods_and_disables_future_days() {
    let mut state = State::default();
    let at = Utc.with_ymd_and_hms(2024, 2, 14, 12, 0, 0).unwrap();
    let store = state.test_storage_mut();
    store.change_timezone(chrono_tz::UTC, at).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    store.complete_task(t, at.with_timezone(&Local)).unwrap();
    let mut clock = ClockReading::now();
    clock.wall = (at + Duration::days(1)).with_timezone(&Local);
    state.selection.task = Some(store.create_task(p, "Active").unwrap());
    state.toggle_timer(clock).unwrap();
    state.show_day(at.date_naive() - Duration::days(1));
    let mut rt = runtime(state);
    open_calendar(&mut rt);
    assert!(rt.presented("activity-2024-02-14").is_some());
    assert!(rt.presented("activity-2024-02-15").is_some());
    assert!(rt.presented("activity-2024-02-13").is_none());
    rt.click("day-2024-02-29");
    rt.frame(0.2);
    assert_eq!(
        rt.state.today.history,
        Some(at.date_naive() - Duration::days(1))
    );
}
