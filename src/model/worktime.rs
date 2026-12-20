use crate::core::time::Time;
use crate::model::workspace::Task;

pub struct WorkTime {
    task: Task,
    start_time: Option<Time>,
    end_time: Option<Time>
}

impl WorkTime {
    pub fn new(task: Task) -> WorkTime {
        WorkTime { task, start_time: None, end_time: None }
    }

    pub fn start(&mut self) {
        self.start_time = Some(Time::now());
    }

    pub fn end(&mut self) {
        self.end_time = Some(Time::now());
    }
}

#[derive(Default)]
pub struct WorkDay {
    work_time_array: Vec<WorkTime>,
}

impl WorkDay {
    pub fn add_work_time(&mut self, work_time: WorkTime) {
        self.work_time_array.push(work_time);
    }


}