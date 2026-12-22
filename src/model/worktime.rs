use crate::core::time::Time;
use crate::model::workspace::Task;
use chrono::{Local, NaiveDate};

pub struct WorkTime {
    task: Task,
    start_time: Option<Time>,
    end_time: Option<Time>,
}

impl WorkTime {
    pub fn new(task: Task) -> WorkTime {
        WorkTime {
            task,
            start_time: None,
            end_time: None,
        }
    }

    pub fn task(&self) -> &Task {
        &self.task
    }

    pub fn start(&mut self) {
        self.start_time = Some(Time::now());
    }

    pub fn end(&mut self) {
        self.end_time = Some(Time::now());
    }
}

pub struct WorkDay {
    date: NaiveDate,
    work_time_array: Vec<WorkTime>,
}

impl Default for WorkDay {
    fn default() -> Self {
        Self::new(Local::now().date_naive())
    }
}

impl WorkDay {
    pub fn new(date: NaiveDate) -> Self {
        Self {
            date,
            work_time_array: Vec::new(),
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn work_times(&self) -> &[WorkTime] {
        &self.work_time_array
    }

    pub fn add_work_time(&mut self, work_time: WorkTime) {
        self.work_time_array.push(work_time);
    }
}
