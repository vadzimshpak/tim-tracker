use crate::{state::State, viewmodel::LoadState};
use rune::{Env, Runtime};

#[test]
fn reports_filter_projects_and_navigate_months() {
    let mut state = State::default();
    state.select_test_task();
    let store = state.test_storage_mut();
    let now = chrono::Utc::now();
    let day = store.settings().day(now).unwrap();
    let at = (day.start + chrono::Duration::minutes(1)).with_timezone(&chrono::Local);
    let task = crate::model::TaskId(1);
    let id = store.start_work_time(Some(task), at).unwrap();
    store
        .finish_work_time(id, at + chrono::Duration::minutes(1))
        .unwrap();
    store
        .create_project(crate::model::WorkspaceId(1), "Other")
        .unwrap();
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    let mut time = 0.;
    let mut click = |rt: &mut Runtime<State>, key: &str| {
        rt.click(key);
        time += 0.5;
        rt.frame(time);
        rt.settle_all();
        rt.frame(time + 0.1);
    };
    click(&mut rt, "reports");
    assert!(rt.presented("export-pdf").is_some());
    assert!(rt.presented("report-row-0").is_some());
    click(&mut rt, "report-prev");
    assert!(rt.presented("report-empty").is_some());
    click(&mut rt, "report-next");
    assert!(rt.presented("report-row-0").is_some());
    click(&mut rt, "report-project-trigger");
    click(&mut rt, "option2");
    let LoadState::Ready(Some(report)) = &rt.state.reports.data else {
        panic!()
    };
    assert_eq!(report.scope, "Work / Other");
    assert!(report.rows.is_empty());
    assert!(rt.key_warnings().unwrap().is_empty());
}
