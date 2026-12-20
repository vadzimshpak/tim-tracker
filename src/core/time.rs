use std::time::SystemTime;

pub struct Time {
    value: u64
}

impl Time {
    pub fn now() -> Time {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as u64;
        
        Time {
            value: now
        }
    }
}