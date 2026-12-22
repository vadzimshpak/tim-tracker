use std::time::SystemTime;

pub struct Time {
    unix_seconds: u64,
}

impl Time {
    pub fn now() -> Self {
        let unix_seconds = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Self { unix_seconds }
    }

    pub fn unix_seconds(&self) -> u64 {
        self.unix_seconds
    }
}
