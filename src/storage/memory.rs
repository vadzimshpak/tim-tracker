use crate::core::storage::Storage;
use crate::model::worktime::WorkDay;

#[derive(Default)]
pub struct MemoryStorage {
    work_day_array: Vec<WorkDay>,
}

impl Storage for MemoryStorage {
    fn new() -> MemoryStorage {
        Self::default()
    }
}
