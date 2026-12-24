use crate::core::storage::{Storage, StorageError, WorkTimeFilter, WorkTimeScope};
use crate::model::{
    Currency, ItemId, ParamOverride, ProjectId, TaskId, WorkDayError, WorkspaceId, WorkspaceParams,
};
use chrono::{DateTime, Duration, Local, TimeZone};

fn noon() -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap()
}

fn setup(storage: &mut dyn Storage) -> (WorkspaceId, ProjectId) {
    let workspace = storage.create_workspace("Test").unwrap();
    let rate = WorkspaceParams::parse_rate("10", Currency::Usd).unwrap();
    storage
        .set_params(ItemId::Workspace(workspace), ParamOverride::Custom(rate))
        .unwrap();
    let project = storage.create_project(workspace, "Project").unwrap();
    (workspace, project)
}

fn workspace_queries_include_all_child_projects_and_only_their_tasks(storage: &mut dyn Storage) {
    use std::collections::HashSet;

    let (workspace, project) = setup(storage);

    let other = storage.create_workspace("Other").unwrap();
    let sibling = storage.create_project(workspace, "Sibling").unwrap();
    let outside = storage.create_project(other, "Outside").unwrap();
    let first = storage.create_task(project, "First").unwrap();
    let second = storage.create_task(sibling, "Second").unwrap();
    storage.create_task(outside, "Outside").unwrap();
    let workspaces: HashSet<_> = storage.workspaces().unwrap().iter().map(|w| w.id).collect();
    assert_eq!(workspaces, HashSet::from([workspace, other]));
    let projects: HashSet<_> = storage
        .projects_by_workspace(workspace)
        .unwrap()
        .iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(projects, HashSet::from([project, sibling]));
    let tasks: HashSet<_> = storage
        .tasks_by_workspace(workspace)
        .unwrap()
        .iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(tasks, HashSet::from([first, second]));
    assert!(
        storage
            .tasks_by_project(project)
            .unwrap()
            .iter()
            .map(|t| t.id)
            .eq([first])
    );
}

fn only_one_active_period_and_failed_completion_preserves_both_records(storage: &mut dyn Storage) {
    let (_, project) = setup(storage);
    let task = storage.create_task(project, "First").unwrap();
    let now = noon();
    let id = storage.start_work_time(Some(task), now).unwrap();
    assert_eq!(
        storage.start_work_time(None, now + Duration::days(1)),
        Err(StorageError::Day(WorkDayError::AlreadyRunning))
    );
    assert!(
        storage
            .complete_task(task, now - Duration::minutes(1))
            .is_err()
    );
    assert!(!storage.task(task).unwrap().unwrap().is_completed());
    assert_eq!(storage.active_work_time().unwrap().unwrap().id, id);
}

fn completing_a_task_keeps_its_history_and_project_link(storage: &mut dyn Storage) {
    let (_, project) = setup(storage);
    let first = storage.create_task(project, "Review").unwrap();
    let start = noon();
    storage.start_work_time(Some(first), start).unwrap();
    storage
        .complete_task(first, start + Duration::minutes(1))
        .unwrap();
    assert!(storage.active_work_time().unwrap().is_none());
    let period_day = storage.day(start.date_naive()).unwrap().unwrap();
    let period = &period_day.work_times()[0];
    let archived = period
        .task_id()
        .and_then(|id| storage.task(id).unwrap())
        .unwrap();
    assert!(archived.is_completed());
    assert_eq!(archived.title, "Review");
    assert_eq!(archived.project_id, project);
    assert_eq!(
        storage
            .task_params(first)
            .unwrap()
            .unwrap()
            .hourly_rate
            .amount(),
        rust_decimal::Decimal::from(10)
    );
    assert_eq!(
        storage.complete_task(TaskId(-1), start),
        Err(StorageError::MissingTask(TaskId(-1)))
    );
}

fn task_completion_keeps_the_first_instant_and_working_day(storage: &mut dyn Storage) {
    let (_, project) = setup(storage);
    let id = storage.create_task(project, "Review").unwrap();
    let at =
        chrono::Utc.with_ymd_and_hms(2026, 1, 1, 1, 30, 0).unwrap() + Duration::nanoseconds(123);
    storage
        .change_timezone(chrono_tz::America::New_York, at)
        .unwrap();
    storage.complete_task(id, at.with_timezone(&Local)).unwrap();
    storage.change_timezone(chrono_tz::UTC, at).unwrap();
    storage
        .complete_task(id, (at + Duration::days(1)).with_timezone(&Local))
        .unwrap();
    let day = chrono::NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();
    let counts = storage
        .completed_tasks_by_day(WorkTimeFilter::day(day))
        .unwrap();
    assert_eq!(counts.get(&day), Some(&1));
    assert_eq!(
        storage.task(id).unwrap().unwrap().status,
        crate::model::TaskStatus::Completed { at, day }
    );
}

fn completion_counts_use_task_dates_and_scope_without_requiring_periods(storage: &mut dyn Storage) {
    use std::collections::BTreeMap;
    let (workspace, project) = setup(storage);
    let sibling = storage.create_project(workspace, "Sibling").unwrap();
    let other = storage.create_workspace("Other").unwrap();
    let outside = storage.create_project(other, "Outside").unwrap();
    let start = noon();
    let from = start.date_naive();
    let to = from + Duration::days(2);
    let first = storage.create_task(project, "First").unwrap();
    storage.complete_task(first, start).unwrap();
    storage.create_task(project, "Still active").unwrap();
    for (parent, offset) in [
        (project, -1),
        (sibling, 0),
        (outside, 0),
        (project, 2),
        (project, 3),
    ] {
        let task = storage.create_task(parent, "Done").unwrap();
        storage
            .complete_task(task, start + Duration::days(offset))
            .unwrap();
    }
    let counts = |scope| {
        storage
            .completed_tasks_by_day(WorkTimeFilter { from, to, scope })
            .unwrap()
    };
    assert_eq!(
        counts(WorkTimeScope::All),
        BTreeMap::from([(from, 3), (to, 1)])
    );
    assert_eq!(
        counts(WorkTimeScope::Workspace(workspace)),
        BTreeMap::from([(from, 2), (to, 1)])
    );
    assert_eq!(
        counts(WorkTimeScope::Project(project)),
        BTreeMap::from([(from, 1), (to, 1)])
    );
    assert_eq!(
        counts(WorkTimeScope::Task(first)),
        BTreeMap::from([(from, 1)])
    );
    assert!(counts(WorkTimeScope::Unassigned).is_empty());
    assert_eq!(
        storage.completed_tasks_by_day(WorkTimeFilter {
            from: to,
            to: from,
            scope: WorkTimeScope::All
        }),
        Err(StorageError::InvalidDateRange)
    );
}

fn periods_filter_by_date_and_scope_including_archived_tasks(storage: &mut dyn Storage) {
    let (workspace, project) = setup(storage);
    let other = storage.create_workspace("Other").unwrap();
    let outside = storage.create_project(other, "Outside").unwrap();
    let first = storage.create_task(project, "First").unwrap();
    let second = storage.create_task(outside, "Second").unwrap();
    let start = noon();
    for (i, task) in [Some(first), Some(second), None, Some(first)]
        .into_iter()
        .enumerate()
    {
        let at = start + Duration::days(i as i64);
        let id = storage.start_work_time(task, at).unwrap();
        storage
            .finish_work_time(id, at + Duration::minutes(1))
            .unwrap();
    }
    storage
        .complete_task(first, start + Duration::days(4))
        .unwrap();
    let from = start.date_naive();
    let to = from + Duration::days(2);
    let ids = |scope| {
        let filter = WorkTimeFilter { from, to, scope };
        let mut streamed = Vec::new();
        storage
            .visit_periods(filter, &mut |day, period| {
                streamed.push((day, period.id));
                Ok(())
            })
            .unwrap();
        let rows = storage.work_times(filter).unwrap();
        assert!(rows.iter().map(|r| (r.day, r.period.id)).eq(streamed));
        rows.into_iter()
            .map(|r| r.period.task_id())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(WorkTimeScope::All), [Some(first), Some(second), None]);
    assert_eq!(ids(WorkTimeScope::Workspace(workspace)), [Some(first)]);
    assert_eq!(ids(WorkTimeScope::Project(outside)), [Some(second)]);
    assert_eq!(ids(WorkTimeScope::Task(first)), [Some(first)]);
    assert_eq!(ids(WorkTimeScope::Unassigned), [None]);
    assert!(matches!(
        storage.work_times(WorkTimeFilter {
            from: to,
            to: from,
            scope: WorkTimeScope::All
        }),
        Err(StorageError::InvalidDateRange)
    ));
}

fn rollover_keeps_historical_rate_and_resolves_current_path(storage: &mut dyn Storage) {
    let (workspace, project) = setup(storage);
    let task = storage.create_task(project, "First").unwrap();
    let start = noon();
    let original = storage.task_params(task).unwrap().unwrap().hourly_rate;
    let id = storage.start_work_time(Some(task), start).unwrap();
    let rate = WorkspaceParams::parse_rate("25.50", Currency::Eur).unwrap();
    storage
        .set_params(ItemId::Workspace(workspace), ParamOverride::Custom(rate))
        .unwrap();
    assert_eq!(
        storage.task_params(task).unwrap().unwrap().hourly_rate,
        rate.hourly_rate
    );
    storage.rename(ItemId::Task(task), "Renamed").unwrap();
    let from = start.date_naive();
    let to = from.succ_opt().unwrap();
    let next = storage
        .checkpoint_work_time(id, start + Duration::days(1))
        .unwrap();
    assert_ne!(id, next);
    let end = start + Duration::days(1);
    assert!(storage.finish_work_time(id, end).is_err());
    assert_eq!(storage.active_work_time().unwrap().unwrap().id, next);
    storage.finish_work_time(next, end).unwrap();
    let rows = storage
        .work_times(WorkTimeFilter {
            from,
            to,
            scope: WorkTimeScope::Task(task),
        })
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!([rows[0].day, rows[1].day], [from, to]);
    assert_eq!(rows[0].period.id, id);
    assert_eq!(rows[1].period.id, next);
    assert_eq!(rows[0].period.ended_at(), Some(rows[1].period.started_at()));
    for row in rows {
        assert_eq!(row.period.hourly_rate(), Some(original));
        assert_eq!(
            row.path,
            Some(["Test", "Project", "Renamed"].map(String::from))
        );
    }
}

fn preserves_short_fragments_across_midnight(storage: &mut dyn Storage) {
    let midnight = chrono::Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    storage.change_timezone(chrono_tz::UTC, midnight).unwrap();
    let fragment = Duration::milliseconds(800);
    for checkpoint in [false, true] {
        let boundary = midnight + Duration::days(if checkpoint { 2 } else { 0 });
        let at = boundary.with_timezone(&Local);
        let mut id = storage.start_work_time(None, at - fragment).unwrap();
        if checkpoint {
            id = storage
                .checkpoint_work_time(id, at + Duration::milliseconds(200))
                .unwrap();
        }
        storage.finish_work_time(id, at + fragment).unwrap();
        for instant in [boundary - fragment, boundary] {
            let day = storage.day(instant.date_naive()).unwrap().unwrap();
            assert_eq!(day.work_times().len(), 1);
            let period = &day.work_times()[0];
            assert_eq!(period.started_at(), instant);
            assert_eq!(period.duration(), fragment);
        }
    }
}

fn short_unassigned_period_is_discarded_without_creating_projects(storage: &mut dyn Storage) {
    let start = noon();
    let id = storage.start_work_time(None, start).unwrap();
    storage
        .finish_work_time(id, start + Duration::milliseconds(500))
        .unwrap();
    assert!(storage.active_work_time().unwrap().is_none());
    assert!(
        storage
            .work_times(WorkTimeFilter::day(start.date_naive()))
            .unwrap()
            .is_empty()
    );
    assert!(storage.workspaces().unwrap().is_empty());
}

fn activity_days_include_only_dates_with_work_or_completions(storage: &mut dyn Storage) {
    let start = noon();
    storage
        .change_timezone(chrono_tz::UTC, start.to_utc())
        .unwrap();
    let at = |offset| start + Duration::days(offset);
    let date = |offset| at(offset).to_utc().date_naive();
    let (_, project) = setup(storage);
    for offset in [0, 2] {
        let task = storage.create_task(project, "Done").unwrap();
        storage.complete_task(task, at(offset)).unwrap();
    }
    for offset in [1, 2, 3] {
        let id = storage.start_work_time(None, at(offset)).unwrap();
        let seconds = if offset == 1 { 0 } else { 5 };
        storage
            .finish_work_time(id, at(offset) + Duration::seconds(seconds))
            .unwrap();
    }
    storage.start_work_time(None, at(4)).unwrap();
    assert_eq!(
        storage.activity_days(date(0), date(4)).unwrap(),
        [date(0), date(2), date(3), date(4)].into()
    );
    assert_eq!(
        storage.activity_days(date(1), date(2)).unwrap(),
        [date(2)].into()
    );
    assert_eq!(
        storage.activity_days(date(2), date(1)),
        Err(StorageError::InvalidDateRange)
    );
}

fn defer_timezone_after_completion_without_tracking(storage: &mut dyn Storage) {
    use chrono_tz::America::New_York;
    let now = chrono::Utc.with_ymd_and_hms(2026, 1, 1, 1, 0, 0).unwrap();
    storage.change_timezone(chrono_tz::UTC, now).unwrap();
    let today = storage.settings().day(now).unwrap();
    let (_, project) = setup(storage);
    let task = storage.create_task(project, "Done").unwrap();
    storage
        .complete_task(task, now.with_timezone(&Local))
        .unwrap();

    storage
        .change_timezone(New_York, now + Duration::minutes(1))
        .unwrap();
    let settings = storage.settings();
    assert_eq!(settings.day(now + Duration::minutes(1)), Some(today));
    let next = settings.day(today.end).unwrap();
    assert_eq!(next.date, today.date.succ_opt().unwrap());
    assert_eq!(next.zone, New_York);
    let counts = storage
        .completed_tasks_by_day(WorkTimeFilter::day(today.date))
        .unwrap();
    assert_eq!(counts.get(&today.date), Some(&1));
}

fn schedule_timezone_after_work_and_split_a_running_period_at_old_midnight(
    storage: &mut dyn Storage,
) {
    use chrono_tz::{America::New_York, Asia::Tokyo, Europe::Berlin};
    let now = noon().to_utc();
    storage.change_timezone(Berlin, now).unwrap();
    let old = storage.settings().day(now).unwrap();
    assert_eq!(old.zone, Berlin);
    let at = now.with_timezone(&Local);
    let first = storage.start_work_time(None, at).unwrap();
    assert_eq!(
        storage.change_timezone(Tokyo, now),
        Err(StorageError::TimerRunning)
    );
    storage
        .finish_work_time(first, at + Duration::minutes(1))
        .unwrap();
    storage
        .change_timezone(New_York, now + Duration::minutes(2))
        .unwrap();
    assert_eq!(
        storage.settings().day(now + Duration::minutes(10)),
        Some(old)
    );
    let boundary = old.end.with_timezone(&Local);
    let id = storage
        .start_work_time(None, boundary - Duration::seconds(30))
        .unwrap();
    let next = storage.checkpoint_work_time(id, boundary).unwrap();
    storage
        .finish_work_time(next, boundary + Duration::seconds(20))
        .unwrap();
    let previous = storage.day(old.date).unwrap().unwrap();
    assert_eq!(previous.span, old);
    assert_eq!(previous.work_times()[1].duration(), Duration::seconds(30));
    let shifted = storage.day(old.date.succ_opt().unwrap()).unwrap().unwrap();
    let records = storage
        .work_times(WorkTimeFilter::day(shifted.date()))
        .unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].day, shifted.date());
    assert_ne!(
        records[0].day,
        records[0]
            .period
            .started_at()
            .with_timezone(&New_York)
            .date_naive()
    );
    assert_eq!(shifted.span.start, old.end);
    assert_eq!(shifted.span.zone, New_York);
    assert_eq!(shifted.work_times()[0].duration(), Duration::seconds(20));
    assert_eq!(shifted.span.end - shifted.span.start, Duration::hours(30));
}

fn conflict_stops_at_boundary_and_preserves_history(storage: &mut dyn Storage) {
    use crate::viewmodel::today::{ClockReading, TimerError, TodayViewModel};
    let (_, project) = setup(storage);
    let midnight = chrono::Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    storage.change_timezone(chrono_tz::UTC, midnight).unwrap();
    for action in 0..3 {
        let boundary = (midnight + Duration::days(action * 4)).with_timezone(&Local);
        let existing = storage
            .start_work_time(None, boundary + Duration::minutes(1))
            .unwrap();
        storage
            .finish_work_time(existing, boundary + Duration::minutes(2))
            .unwrap();
        let task = storage.create_task(project, "Review").unwrap();
        let mut vm = TodayViewModel::default();
        let mut clock = ClockReading::now();
        clock.wall = boundary - Duration::hours(25);
        vm.toggle_timer(storage, Some(task), clock).unwrap();
        let elapsed = Duration::hours(25) + Duration::minutes(3);
        clock.wall += elapsed;
        clock.monotonic += elapsed.to_std().unwrap();
        let result = match action {
            0 => vm.follow_clock(storage, clock),
            1 => vm.stop_timer(storage, clock),
            _ => vm.complete_task(storage, task, clock),
        };
        assert!(matches!(result, Err(TimerError::RolloverConflict)));
        assert!(!vm.is_timer_running());
        assert!(storage.active_work_time().unwrap().is_none());
        let today = boundary.to_utc().date_naive();
        let previous = storage.day(today.pred_opt().unwrap()).unwrap().unwrap();
        assert_eq!(previous.work_times()[0].ended_at(), Some(boundary.to_utc()));
        let day = storage.day(today).unwrap().unwrap();
        assert_eq!(day.work_times().len(), 1);
        assert_eq!(day.work_times()[0].id, existing);
        assert_eq!(
            storage.task(task).unwrap().unwrap().is_completed(),
            action == 2
        );
    }
}

// Each backend supplies a fresh, empty store for every case.
macro_rules! storage_contract {
    ($fresh:expr) => {
        storage_contract!($fresh;
            workspace_queries_include_all_child_projects_and_only_their_tasks,
            only_one_active_period_and_failed_completion_preserves_both_records,
            completing_a_task_keeps_its_history_and_project_link,
            task_completion_keeps_the_first_instant_and_working_day,
            completion_counts_use_task_dates_and_scope_without_requiring_periods,
            periods_filter_by_date_and_scope_including_archived_tasks,
            rollover_keeps_historical_rate_and_resolves_current_path,
            conflict_stops_at_boundary_and_preserves_history,
            preserves_short_fragments_across_midnight,
            short_unassigned_period_is_discarded_without_creating_projects,
            activity_days_include_only_dates_with_work_or_completions,
            defer_timezone_after_completion_without_tracking,
            schedule_timezone_after_work_and_split_a_running_period_at_old_midnight,
        );
    };
    ($fresh:expr; $($case:ident),+ $(,)?) => {
        $(
            #[test]
            fn $case() {
                super::$case(&mut $fresh);
            }
        )+
    };
}

mod memory {
    storage_contract!(crate::storage::memory::MemoryStorage::default());
}

mod sqlite {
    storage_contract!(crate::storage::sqlite::SqliteStorage::open(":memory:").unwrap());
}
