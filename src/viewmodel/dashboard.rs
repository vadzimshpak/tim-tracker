use chrono::{Duration, NaiveDate};

#[derive(Default)]
pub struct DashboardViewModel {
    pub range: Period,
    pub chart_width: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Period {
    #[default]
    Week,
    TwoWeeks,
    ThirtyDays,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::Week, Self::TwoWeeks, Self::ThirtyDays];

    pub fn days(self) -> usize {
        match self {
            Self::Week => 7,
            Self::TwoWeeks => 14,
            Self::ThirtyDays => 30,
        }
    }

    pub fn demo(self, today: NaiveDate) -> Vec<DailyStats> {
        // Oldest to newest, in whole USD and completed tasks.
        const SAMPLE: [(u32, u32); 30] = [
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
        SAMPLE[SAMPLE.len() - self.days()..]
            .iter()
            .enumerate()
            .map(|(i, &(usd, tasks))| DailyStats {
                date: today - Duration::days((self.days() - 1 - i) as i64),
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
        assert_eq!(days, month[30 - range.days()..]);
        assert_eq!(days.last().unwrap().date, today);
        assert!(
            days.windows(2)
                .all(|pair| pair[0].date.succ_opt() == Some(pair[1].date))
        );
    }
}
