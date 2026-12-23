use chrono::{DateTime, Local, NaiveDate};

pub fn start_of_day(date: NaiveDate) -> Option<DateTime<Local>> {
    // In some time zones a clock change skips midnight or repeats it.
    (0..1440).find_map(|minute| {
        date.and_hms_opt(minute / 60, minute % 60, 0)?
            .and_local_timezone(Local)
            .earliest()
    })
}

pub fn next_day_start(date: NaiveDate) -> Option<DateTime<Local>> {
    // A time zone transition can skip an entire calendar date.
    date.succ_opt()?.iter_days().find_map(start_of_day)
}
