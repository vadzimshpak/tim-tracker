use super::LoadState;
pub use crate::core::statistics::series::{Grouping, PeriodStats};
use crate::core::{
    statistics::series,
    storage::{Storage, StorageError, StorageResult, WorkTimeFilter, WorkTimeScope},
};
use crate::model::Currency;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use rust_decimal::Decimal;

#[derive(Default)]
pub struct DashboardViewModel {
    pub data: LoadState<Vec<PeriodStats>>,
    pub loaded_day: Option<NaiveDate>,
    pub range: Period,
    pub grouping: Grouping,
    pub chart_width: f32,
    pub hovered_index: Option<usize>,
    pub period_hover: Option<PeriodHover>,
    pub rate_note: Option<String>,
    pub currency_open: bool,
    pub currencies: Vec<Currency>,
    pub selected_currency: Option<Currency>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeriodHover {
    Dates,
    Menu,
}

impl DashboardViewModel {
    pub fn refresh(&mut self, storage: &dyn Storage, now: DateTime<Utc>) {
        self.rate_note = crate::core::exchange::Conversion::note(storage);
        self.loaded_day = storage.settings().day(now).map(|d| d.date);
        self.data = self.load(storage, now).into();
        self.currency_open = false;
        self.currencies = match &self.data {
            LoadState::Ready(stats) => Currency::ALL
                .into_iter()
                .filter(|c| stats.iter().any(|p| p.work.currencies().any(|v| v == *c)))
                .collect(),
            LoadState::Error(_) => Vec::new(),
        };
        self.hovered_index = None;
        self.period_hover = None;
    }

    pub fn tick(&mut self, now: DateTime<Utc>) {
        if let LoadState::Ready(stats) = &mut self.data
            && let Some(current) = stats.last_mut()
        {
            current.tick(now);
        }
    }

    fn load(&self, storage: &dyn Storage, now: DateTime<Utc>) -> StorageResult<Vec<PeriodStats>> {
        let today = self.loaded_day.ok_or(StorageError::InvalidDay)?;
        let from = self.start(today).ok_or(StorageError::InvalidDateRange)?;
        series::load(
            storage,
            WorkTimeFilter {
                from,
                to: today,
                scope: WorkTimeScope::All,
            },
            self.grouping,
            now,
        )
    }

    fn start(&self, today: NaiveDate) -> Option<NaiveDate> {
        match self.grouping {
            Grouping::Days => today.checked_sub_signed(Duration::days(self.range.days(today) - 1)),
            Grouping::Months => today.with_ordinal(1),
            Grouping::Years => NaiveDate::from_ymd_opt(today.year() - 4, 1, 1),
        }
    }

    pub fn currency(&self) -> Currency {
        self.selected_currency
            .filter(|c| self.currencies.contains(c))
            .or_else(|| self.currencies.first().copied())
            .unwrap_or(Currency::Usd)
    }

    pub fn metrics(&self, stats: &[PeriodStats]) -> (Decimal, u64) {
        let currency = self.currency();
        let selected = self
            .hovered_index
            .and_then(|i| stats.get(i))
            .map_or(stats, std::slice::from_ref);
        (
            selected.iter().map(|p| p.work.amount(currency)).sum(),
            selected.iter().map(|p| u64::from(p.tasks)).sum(),
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    #[default]
    Week,
    TwoWeeks,
    ThirtyDays,
    CurrentMonth,
}

impl Period {
    #[cfg(test)]
    const ALL: [Self; 4] = [
        Self::Week,
        Self::TwoWeeks,
        Self::ThirtyDays,
        Self::CurrentMonth,
    ];

    pub fn days(self, today: NaiveDate) -> i64 {
        match self {
            Self::Week => 7,
            Self::TwoWeeks => 14,
            Self::ThirtyDays => 30,
            Self::CurrentMonth => i64::from(today.day()),
        }
    }
}

#[test]
fn ranges_start_on_calendar_boundaries() {
    let mut vm = DashboardViewModel::default();
    for (year, month, day) in [(2026, 1, 1), (2026, 1, 31), (2024, 2, 29), (2026, 4, 15)] {
        let today = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        vm.grouping = Grouping::Days;
        for range in Period::ALL {
            vm.range = range;
            assert_eq!(
                today
                    .signed_duration_since(vm.start(today).unwrap())
                    .num_days()
                    + 1,
                range.days(today)
            );
        }
        assert_eq!(vm.start(today), today.with_day(1));
        vm.grouping = Grouping::Months;
        assert_eq!(vm.start(today), NaiveDate::from_ymd_opt(year, 1, 1));
        vm.grouping = Grouping::Years;
        assert_eq!(vm.start(today), NaiveDate::from_ymd_opt(year - 4, 1, 1));
    }
}

#[test]
fn sqlite_dashboard_agrees_with_today_and_preserves_historical_currency() {
    use crate::model::{ItemId, ParamOverride, WorkspaceParams};
    use crate::viewmodel::today::TimelineEntriesViewModel;
    use chrono::{Local, TimeZone};
    let mut store = crate::storage::sqlite::SqliteStorage::open(":memory:").unwrap();
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 13, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, now).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    let rate = WorkspaceParams::parse_rate("20", Currency::Eur).unwrap();
    store
        .set_params(ItemId::Project(p), ParamOverride::Custom(rate))
        .unwrap();
    for seconds in [4, 2] {
        let at = (now - Duration::seconds(seconds)).with_timezone(&Local);
        let id = store.start_work_time(Some(t), at).unwrap();
        store
            .finish_work_time(id, at + Duration::seconds(1))
            .unwrap();
    }
    store.complete_task(t, now.with_timezone(&Local)).unwrap();
    store
        .set_params(ItemId::Project(p), ParamOverride::Inherit)
        .unwrap();
    let today = TimelineEntriesViewModel::load(&store, now.with_timezone(&Local)).unwrap();
    let mut vm = DashboardViewModel::default();
    for grouping in [Grouping::Days, Grouping::Months, Grouping::Years] {
        vm.grouping = grouping;
        vm.refresh(&store, now);
        assert_eq!(vm.currencies, [Currency::Eur]);
        let LoadState::Ready(stats) = &vm.data else {
            panic!("dashboard query failed")
        };
        assert_eq!(
            stats.last().unwrap().work.earnings(),
            today.summary.earnings()
        );
        assert_eq!(vm.metrics(stats), (Decimal::new(2, 2), 1));
    }
}

#[test]
fn unified_dashboard_converts_live_and_finished_periods_without_changing_today() {
    use crate::{model::CurrencyDisplay, viewmodel::today::TimelineEntriesViewModel};
    use chrono::{Local, TimeZone};
    let mut store = crate::storage::memory::MemoryStorage::default();
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, now).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let task = store.create_task(p, "Task").unwrap();
    let at = now.with_timezone(&Local);
    let id = store
        .start_work_time(Some(task), at - Duration::hours(2))
        .unwrap();
    store.finish_work_time(id, at - Duration::hours(1)).unwrap();
    store.start_work_time(Some(task), at).unwrap();
    store
        .set_currency_display(CurrencyDisplay::unified(Currency::Pln))
        .unwrap();
    let mut vm = DashboardViewModel::default();
    vm.refresh(&store, now);
    assert_eq!(vm.currency(), Currency::Usd);
    assert!(vm.rate_note.is_some());
    store
        .save_exchange_rates(crate::core::exchange::sample_rates())
        .unwrap();
    for grouping in [Grouping::Days, Grouping::Months, Grouping::Years] {
        vm.grouping = grouping;
        vm.refresh(&store, now);
        vm.tick(now + Duration::minutes(30));
        assert_eq!(vm.currencies, [Currency::Pln]);
        let LoadState::Ready(stats) = &vm.data else {
            panic!()
        };
        assert_eq!(vm.metrics(stats).0, Decimal::from(120));
        vm.hovered_index = Some(stats.len() - 1);
        assert_eq!(vm.metrics(stats).0, Decimal::from(120));
    }
    let today = TimelineEntriesViewModel::load(&store, at).unwrap();
    assert_eq!(today.summary.amount(Currency::Usd), Decimal::from(20));
}
