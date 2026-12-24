use super::WorkSummary;
use crate::core::storage::{Storage, StorageError, StorageResult, WorkTimeFilter};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grouping {
    #[default]
    Days,
    Months,
    Years,
}

impl Grouping {
    fn key(self, date: NaiveDate) -> i32 {
        match self {
            Self::Days => date.num_days_from_ce(),
            Self::Months => date.year() * 12 + date.month0() as i32,
            Self::Years => date.year(),
        }
    }
}

pub struct PeriodStats {
    pub date: NaiveDate,
    pub work: WorkSummary,
    pub tasks: u32,
    active: Option<(WorkSummary, crate::model::WorkTime)>,
}

impl PeriodStats {
    pub fn tick(&mut self, now: DateTime<Utc>) {
        if let Some((finished, period)) = &self.active {
            self.work.clone_from(finished);
            self.work.include(period, now);
        }
    }
}

pub fn load(
    storage: &dyn Storage,
    filter: WorkTimeFilter,
    grouping: Grouping,
    now: DateTime<Utc>,
) -> StorageResult<Vec<PeriodStats>> {
    let conversion = crate::core::exchange::Conversion::from_storage(storage);
    let counts = storage.completed_tasks_by_day(filter)?;
    let mut groups = BTreeMap::new();
    // Keep an entry for empty intervals, including a partial first or last month.
    for date in filter.from.iter_days().take_while(|day| *day <= filter.to) {
        groups
            .entry(grouping.key(date))
            .or_insert_with(|| PeriodStats {
                date,
                work: WorkSummary::for_display(conversion.clone()),
                tasks: 0,
                active: None,
            });
    }
    storage.visit_periods(filter, &mut |day, period| {
        let group = groups
            .get_mut(&grouping.key(day))
            .ok_or(StorageError::InvalidDay)?;
        if period.is_running() {
            group.active = Some((group.work.clone(), period));
        } else {
            group.work.include(&period, now);
        }
        Ok(())
    })?;
    for (date, count) in counts {
        let group = groups
            .get_mut(&grouping.key(date))
            .ok_or(StorageError::InvalidDay)?;
        group.tasks += count;
    }
    for group in groups.values_mut() {
        group.tick(now);
    }
    Ok(groups.into_values().collect())
}

#[test]
fn groups_by_working_day_month_and_year_including_empty_days() {
    use crate::core::storage::WorkTimeScope;
    use crate::model::{Currency, Money};
    use crate::storage::memory::MemoryStorage;
    use chrono::{Duration, Local, TimeZone};
    let mut store = MemoryStorage::default();
    let start = Utc.with_ymd_and_hms(2025, 12, 31, 12, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, start).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    for offset in [0, 2] {
        let at = (start + Duration::seconds(offset)).with_timezone(&Local);
        let id = store.start_work_time(Some(t), at).unwrap();
        store
            .finish_work_time(id, at + Duration::seconds(1))
            .unwrap();
    }
    let end = start + Duration::days(2);
    store.complete_task(t, end.with_timezone(&Local)).unwrap();
    let filter = WorkTimeFilter {
        from: start.date_naive(),
        to: end.date_naive(),
        scope: WorkTimeScope::All,
    };
    for grouping in [Grouping::Days, Grouping::Months, Grouping::Years] {
        let stats = load(&store, filter, grouping, end).unwrap();
        assert_eq!(stats.len(), if grouping == Grouping::Days { 3 } else { 2 });
        assert_eq!(stats[0].date, filter.from);
        assert_eq!(
            stats[0].work.earnings(),
            [Money::from_cents(2, Currency::Usd)]
        );
        assert_eq!(stats[0].tasks, 0);
        assert_eq!(stats[1].work.duration, Duration::zero());
        assert_eq!(stats.last().unwrap().tasks, 1);
    }
}
