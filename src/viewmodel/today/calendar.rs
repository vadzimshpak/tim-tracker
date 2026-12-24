use crate::core::storage::{Storage, StorageError, StorageResult};
use chrono::{Datelike, Months, NaiveDate};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CalendarHover {
    Trigger,
    Menu,
}

pub struct Calendar {
    pub month: NaiveDate,
    pub today: NaiveDate,
    pub activity: BTreeSet<NaiveDate>,
    pub hover: Option<CalendarHover>,
}

impl Calendar {
    pub fn load(storage: &dyn Storage, date: NaiveDate, today: NaiveDate) -> StorageResult<Self> {
        let month = date.with_day(1).ok_or(StorageError::InvalidDay)?;
        let end = month
            .checked_add_months(Months::new(1))
            .and_then(|date| date.pred_opt())
            .ok_or(StorageError::InvalidDay)?;
        let activity = storage.activity_days(month, end.min(today))?;
        Ok(Self {
            month,
            today,
            activity,
            hover: None,
        })
    }
}
