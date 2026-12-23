use chrono_tz::Tz;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub timezone: Tz,
}

impl Default for Settings {
    fn default() -> Self {
        let timezone = iana_time_zone::get_timezone()
            .ok()
            .and_then(|name| name.parse().ok())
            .unwrap_or(chrono_tz::UTC);
        Self { timezone }
    }
}

impl Settings {
    pub fn day(self, at: chrono::DateTime<chrono::Utc>) -> Option<crate::core::calendar::DaySpan> {
        let date = at.with_timezone(&self.timezone).date_naive();
        crate::core::calendar::DaySpan::new(date, self.timezone)
    }
}
