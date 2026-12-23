use chrono::{Datelike, Duration, NaiveDate};

#[derive(Default)]
pub struct DashboardViewModel {
    pub range: Period,
    pub chart_width: f32,
    pub hovered_day: Option<usize>,
}

impl DashboardViewModel {
    pub fn metrics(&self, days: &[DailyStats]) -> (u32, u32) {
        match self.hovered_day.and_then(|index| days.get(index)) {
            Some(day) => (day.usd, day.tasks),
            None => DailyStats::totals(days),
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
    pub const ALL: [Self; 4] = [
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

    pub fn demo(self, today: NaiveDate) -> Vec<DailyStats> {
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
            .map(|(i, &(usd, tasks))| DailyStats {
                date: today - Duration::days((length - 1 - i) as i64),
                usd,
                tasks,
            })
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct DailyStats {
    pub date: NaiveDate,
    pub usd: u32,
    pub tasks: u32,
}

impl DailyStats {
    pub fn totals(days: &[Self]) -> (u32, u32) {
        (
            days.iter().map(|d| d.usd).sum(),
            days.iter().map(|d| d.tasks).sum(),
        )
    }
}

#[test]
fn periods_share_the_same_recent_days_across_years() {
    let today = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    assert_eq!(DailyStats::totals(&Period::Week.demo(today)), (925, 33));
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
