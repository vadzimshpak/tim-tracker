#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Dashboard integration follows in the next step")
)]
pub mod series;

use crate::model::{Money, WorkTime};
use chrono::{DateTime, Duration, Utc};

#[derive(Default, Clone)]
pub struct WorkSummary {
    pub duration: Duration,
    totals: Vec<Money>,
}

impl WorkSummary {
    pub fn include(&mut self, period: &WorkTime, now: DateTime<Utc>) {
        self.duration += period.duration_at(now);
        // Unassigned time contributes duration without introducing a currency.
        if period.hourly_rate().is_some() {
            period.earnings_at(now).accumulate(&mut self.totals);
        }
    }

    pub fn earnings(&self) -> &[Money] {
        if self.totals.is_empty() {
            &[Money::ZERO_USD]
        } else {
            &self.totals
        }
    }
}

#[test]
fn summary_groups_rounded_earnings_and_counts_unassigned_time() {
    use crate::model::{Currency, TaskId, TaskSnapshot, WorkTimeId};
    let mut summary = WorkSummary::default();
    let now = Utc::now();
    for (i, currency) in [
        Some(Currency::Eur),
        None,
        Some(Currency::Usd),
        Some(Currency::Eur),
    ]
    .into_iter()
    .enumerate()
    {
        let task = currency.map(|currency| TaskSnapshot {
            id: TaskId(1),
            hourly_rate: Money::from_cents(2000, currency),
        });
        let start = now - Duration::days(i as i64 + 1);
        let mut period = WorkTime::start_at(WorkTimeId(i as i64 + 1), task, start);
        period.end_at(start + Duration::seconds(1)).unwrap();
        summary.include(&period, now);
    }
    assert_eq!(summary.duration, Duration::seconds(4));
    assert_eq!(
        summary.earnings(),
        [
            Money::from_cents(1, Currency::Usd),
            Money::from_cents(2, Currency::Eur)
        ]
    );
}
