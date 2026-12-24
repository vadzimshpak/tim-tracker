use crate::{state::State, viewmodel::LoadState};
use rune::{Env, Runtime};

#[test]
fn scrolling_report_tasks_keeps_overview_fixed() {
    let mut state = State::default();
    state.select_test_task();
    let store = state.test_storage_mut();
    let day = store.settings().day(chrono::Utc::now()).unwrap();
    for i in 0..20 {
        let task = store
            .create_task(crate::model::ProjectId(1), &format!("Task {i}"))
            .unwrap();
        let at = (day.start + chrono::Duration::minutes(i)).with_timezone(&chrono::Local);
        let id = store.start_work_time(Some(task), at).unwrap();
        store
            .finish_work_time(id, at + chrono::Duration::minutes(1))
            .unwrap();
    }
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.click("reports");
    rt.frame(0.5);
    rt.settle_all();
    rt.frame(0.6);
    let summary = rt.presented("report-summary").unwrap().0;
    let [_, top, _, height] = rt.presented("report-tasks").unwrap().0;
    assert!(top > summary[1] + summary[3] && top + height <= 651.);
    assert!(
        rt.presented("report-row-19")
            .is_none_or(|(rect, _)| rect[1] >= top + height)
    );
    rt.update(|_, tx| tx.scroll_to_bottom_instant("report-tasks"));
    rt.frame(1.);
    let [_, y, _, h] = rt.presented("report-row-19").unwrap().0;
    assert!(y >= top && y + h <= top + height + 1.);
    assert_eq!(rt.presented("report-summary").unwrap().0, summary);
}

#[test]
fn seven_currencies_share_one_chart_and_leave_room_for_tasks() {
    use crate::model::{Currency, ItemId, ParamOverride, WorkspaceParams};
    let mut state = State::default();
    state.select_test_task();
    let store = state.test_storage_mut();
    let day = store.settings().day(chrono::Utc::now()).unwrap();
    for (i, curr) in Currency::ALL.into_iter().enumerate() {
        let at = (day.start + chrono::Duration::minutes(i as i64)).with_timezone(&chrono::Local);
        let task = store
            .create_task(crate::model::ProjectId(1), &format!("Task {i}"))
            .unwrap();
        store
            .set_params(
                ItemId::Task(task),
                ParamOverride::Custom(WorkspaceParams::parse_rate("60", curr).unwrap()),
            )
            .unwrap();
        let id = store.start_work_time(Some(task), at).unwrap();
        store
            .finish_work_time(id, at + chrono::Duration::minutes(1))
            .unwrap();
    }
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    for (index, key) in ["reports", "report-currency-trigger", "option1"]
        .into_iter()
        .enumerate()
    {
        rt.click(key);
        rt.frame(index as f64 + 0.5);
        rt.settle_all();
        rt.frame(index as f64 + 0.6);
    }
    assert_eq!(rt.state.reports.chart_currency, Some(Currency::Eur));
    let [_, top, _, height] = rt.presented("report-tasks").unwrap().0;
    assert!(top + height <= 600. && height >= 95., "{top} {height}");
    let LoadState::Ready(Some(report)) = &rt.state.reports.data else {
        panic!()
    };
    assert_eq!(crate::reports::format::charts(report).count(), 7);
}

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
