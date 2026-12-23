use super::SqliteStorage;
use crate::core::storage::Storage;
use chrono::{Duration, Local, TimeZone};
use std::path::PathBuf;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "tim-test-{}-{}",
            std::process::id(),
            std::thread::current()
                .name()
                .unwrap_or("db")
                .replace(':', "_")
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn open(&self) -> SqliteStorage {
        SqliteStorage::open(self.0.join("tim.sqlite3")).unwrap()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0.join("tim.sqlite3"));
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn reopening_preserves_archive_and_work_history() {
    let dir = TestDirectory::new();
    let mut store = dir.open();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    let at = Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    let id = store.start_work_time(Some(t), at).unwrap();
    store.complete_task(t, at + Duration::minutes(3)).unwrap();
    drop(store);
    let store = dir.open();
    assert_eq!(
        store.task_path(t).unwrap().unwrap(),
        ["Work", "Project", "Task"]
    );
    assert!(store.task(t).unwrap().unwrap().completed);
    let day = store.day(at.date_naive()).unwrap().unwrap();
    assert_eq!(day.work_times()[0].id, id);
    assert_eq!(day.work_times()[0].duration(), Duration::minutes(3));
}
