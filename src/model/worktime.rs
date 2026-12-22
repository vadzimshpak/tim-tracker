use crate::core::time::Time;
use crate::model::workspace::TaskId;
use chrono::{Local, NaiveDate};

pub struct WorkTime {
    task_id: TaskId,
    started_at: Option<Time>,
    ended_at: Option<Time>,
}

impl WorkTime {
    pub fn new(task_id: TaskId) -> Self {
        Self {
            task_id,
            started_at: None,
            ended_at: None,
        }
    }

    pub fn task_id(&self) -> TaskId {
        self.task_id
    }

    pub fn start(&mut self) {
        self.started_at = Some(Time::now());
    }

    pub fn end(&mut self) {
        self.ended_at = Some(Time::now());
    }
}

pub struct WorkDay {
    date: NaiveDate,
    work_times: Vec<WorkTime>,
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
            work_times: Vec::new(),
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn work_times(&self) -> &[WorkTime] {
        &self.work_times
    }

    pub fn add_work_time(&mut self, work_time: WorkTime) {
        self.work_times.push(work_time);
    }
}
