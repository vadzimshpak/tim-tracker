use crate::model::worktime::WorkDay;

pub trait Storage {
    /// Storage initialization
    fn new() -> Self
    where
        Self: Sized;

    /// Reads the current local day without creating an empty record.
    fn today(&self) -> Option<&WorkDay>;

    /// Creates the current local day on first write.
    fn today_mut(&mut self) -> &mut WorkDay;
}
