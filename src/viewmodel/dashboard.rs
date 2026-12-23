use chrono::{Datelike, Duration, NaiveDate};

#[derive(Default)]
pub struct DashboardViewModel {
    pub range: Period,
    pub grouping: Grouping,
    pub chart_width: f32,
    pub hovered_index: Option<usize>,
    pub period_hover: Option<PeriodHover>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeriodHover {
    Dates,
    Menu,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grouping {
    #[default]
    Days,
    Months,
    Years,
}

impl DashboardViewModel {
    pub fn demo(&self, today: NaiveDate) -> Vec<PeriodStats> {
        match self.grouping {
            Grouping::Days => self.range.demo(today),
            Grouping::Months => (1..=today.month())
                .map(|month| demo_month(today.year(), month, today))
                .collect(),
            Grouping::Years => (today.year() - 4..=today.year())
                .map(|year| {
                    let mut total = demo_month(year, 1, today);
                    let last = if year == today.year() {
                        today.month()
                    } else {
                        12
                    };
                    for month in 2..=last {
                        let stats = demo_month(year, month, today);
                        total.usd += stats.usd;
                        total.tasks += stats.tasks;
                    }
                    total
                })
                .collect(),
        }
    }

    pub fn metrics(&self, stats: &[PeriodStats]) -> (u32, u32) {
        match self.hovered_index.and_then(|index| stats.get(index)) {
            Some(period) => (period.usd, period.tasks),
            None => PeriodStats::totals(stats),
        }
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

    pub fn days(self, today: NaiveDate) -> usize {
        match self {
            Self::Week => 7,
            Self::TwoWeeks => 14,
            Self::ThirtyDays => 30,
            Self::CurrentMonth => today.day() as usize,
        }
    }

    pub fn demo(self, today: NaiveDate) -> Vec<PeriodStats> {
        // Oldest to newest, in whole USD and completed tasks.
        const SAMPLE: [(u32, u32); 31] = [
            (120, 4),
            (80, 3),
            (105, 5),
            (125, 3),
            (95, 4),
            (160, 6),
            (50, 1),
            (0, 0),
            (145, 4),
            (90, 2),
            (175, 7),
            (120, 3),
            (150, 5),
            (60, 3),
            (0, 0),
            (105, 6),
            (180, 5),
            (125, 4),
            (150, 7),
            (95, 2),
            (40, 1),
            (0, 0),
            (125, 4),
            (95, 3),
            (135, 4),
            (85, 5),
            (175, 6),
            (110, 2),
            (155, 7),
            (190, 5),
            (75, 4),
        ];
        let length = self.days(today);
        SAMPLE[SAMPLE.len() - length..]
            .iter()
            .enumerate()
            .map(|(i, &(usd, tasks))| PeriodStats {
                date: today - Duration::days((length - 1 - i) as i64),
                usd,
                tasks,
            })
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct PeriodStats {
    pub date: NaiveDate,
    pub usd: u32,
    pub tasks: u32,
}

impl PeriodStats {
    pub fn totals(days: &[Self]) -> (u32, u32) {
        (
            days.iter().map(|d| d.usd).sum(),
            days.iter().map(|d| d.tasks).sum(),
        )
    }
}

// Only the current month needs daily detail. Earlier months use sample totals.
fn demo_month(year: i32, month: u32, today: NaiveDate) -> PeriodStats {
    let date = NaiveDate::from_ymd_opt(year, month, 1).expect("valid calendar month");
    let (usd, tasks) = if year == today.year() && month == today.month() {
        PeriodStats::totals(&Period::CurrentMonth.demo(today))
    } else {
        const MONTHS: [(u32, u32); 12] = [
            (2350, 75),
            (2960, 84),
            (3250, 72),
            (2500, 66),
            (3880, 95),
            (2820, 80),
            (1950, 62),
            (2650, 87),
            (3400, 91),
            (3000, 70),
            (3750, 98),
            (2020, 57),
        ];
        let (usd, tasks) = MONTHS[month as usize - 1];
        let age = (today.year() - year) as u32;
        (usd - age * 250, tasks - age * 5)
    };
    PeriodStats { date, usd, tasks }
}

#[test]
fn periods_share_the_same_recent_days_across_years() {
    let today = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    assert_eq!(PeriodStats::totals(&Period::Week.demo(today)), (925, 33));
    let month = Period::ThirtyDays.demo(today);
    for range in Period::ALL {
        let days = range.demo(today);
        assert_eq!(days, month[30 - range.days(today)..]);
        assert_eq!(days.last().unwrap().date, today);
        assert!(
            days.windows(2)
                .all(|pair| pair[0].date.succ_opt() == Some(pair[1].date))
        );
    }
}

#[test]
fn current_month_starts_on_the_first_and_ends_today() {
    for (year, month, day) in [(2026, 1, 1), (2026, 1, 31), (2024, 2, 29), (2026, 4, 15)] {
        let today = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        let days = Period::CurrentMonth.demo(today);
        assert_eq!(days.len(), day as usize);
        assert_eq!(days[0].date, today.with_day(1).unwrap());
        assert_eq!(days.last().unwrap().date, today);
    }
}

#[test]
fn grouping_keeps_current_month_and_year_totals_consistent() {
    for (month, day) in [(1, 1), (2, 29), (12, 31)] {
        let today = NaiveDate::from_ymd_opt(2024, month, day).unwrap();
        let mut vm = DashboardViewModel {
            range: Period::CurrentMonth,
            ..Default::default()
        };
        let month_total = vm.metrics(&vm.demo(today));
        vm.grouping = Grouping::Months;
        let months = vm.demo(today);
        assert_eq!(months.len(), month as usize);
        assert_eq!(months[0].date.month(), 1);
        let year_total = vm.metrics(&months);
        vm.hovered_index = Some(months.len() - 1);
        assert_eq!(vm.metrics(&months), month_total);
        vm.grouping = Grouping::Years;
        let years = vm.demo(today);
        assert_eq!(years.len(), 5);
        assert_eq!(years[0].date.year(), 2020);
        vm.hovered_index = Some(4);
        assert_eq!(vm.metrics(&years), year_total);
    }
}
