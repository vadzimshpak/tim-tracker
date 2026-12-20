use crate::model::worktime::WorkDay;

pub trait Storage {
    /// Storage initialization
    fn new() -> Self where Self: Sized;
}

