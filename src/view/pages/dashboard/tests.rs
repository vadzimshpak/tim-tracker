use crate::state::State;
use crate::viewmodel::dashboard::{Grouping, Period};
use rune::{Env, Runtime};

#[test]
fn dashboard_switches_ranges_and_fits_narrow_windows() {
    let mut rt = Runtime::new(
        State::default(),
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.1);
    let [tx, ty, tw, th] = rt.presented("dashboard-title").unwrap().0;
    let [gx, gy, gw, gh] = rt.presented("grouping-picker").unwrap().0;
    let [cx, cy, cw, _] = rt.presented("dashboard-card").unwrap().0;
    assert!(tx + tw < gx && gy + gh < cy);
    assert!((ty + th / 2. - gy - gh / 2.).abs() < 1.);
    assert!((gx + gw - cx - cw).abs() < 1.);
    let [x, y, w, h] = rt.presented("dashboard-metrics").unwrap().0;
    let [left, top, _, height] = rt.presented("dashboard-dates").unwrap().0;
    assert!(x + w < left);
    assert!((y + h / 2. - top - height / 2.).abs() < 1.);
    assert!(rt.presented("range-7").is_none());
    rt.pointer_move(left + 8., top + height / 2.);
    rt.frame(0.2);
    assert!(rt.presented("range-7").is_some());
    rt.pointer_move(0., 0.);
    rt.frame(0.2);
    assert!(rt.presented("range-7").is_none());
    let initial = rt.presented("dashboard-bars").unwrap().0[2];
    assert_eq!(rt.state.dashboard.range, Period::Week);
    choose_period(&mut rt, "range-month");
    rt.frame(0.15);
    assert_eq!(rt.state.dashboard.range, Period::CurrentMonth);
    for (days, period) in [
        (14, Period::TwoWeeks),
        (30, Period::ThirtyDays),
        (7, Period::Week),
    ] {
        choose_period(&mut rt, &format!("range-{days}"));
        rt.frame(0.2);
        assert_eq!(rt.state.dashboard.range, period);
        assert!(rt.presented(&format!("date-{}", days - 1)).is_some());
    }
    choose_period(&mut rt, "range-30");
    rt.set_viewport((560., 650.), 1.);
    rt.frame(0.3);
    rt.frame(1.0);
    rt.frame(1.1);
    let [_, y, _, h] = rt.presented("dashboard-metrics").unwrap().0;
    let [_, top, _, _] = rt.presented("dashboard-dates").unwrap().0;
    choose_period(&mut rt, "range-7");
    assert!(top >= y + h);
    let narrow = rt.presented("dashboard-bars").unwrap().0[2];
    assert!(narrow > 80. && narrow < initial);
    let viewport = rt.presented("dashboard-chart").unwrap().0[2];
    assert!((narrow - viewport).abs() < 1.);
    assert!(rt.key_warnings().unwrap().is_empty());
}

#[test]
fn hover_reveals_a_skipped_date_and_restores_labels_on_exit() {
    use crate::core::storage::Storage;
    use chrono::{Duration, Local, Utc};
    let mut store = crate::storage::memory::MemoryStorage::default();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let t = store.create_task(p, "Task").unwrap();
    let now = Utc::now();
    let yesterday =
        (store.settings().day(now).unwrap().start - Duration::hours(2)).with_timezone(&Local);
    let id = store.start_work_time(Some(t), yesterday).unwrap();
    store
        .finish_work_time(id, yesterday + Duration::hours(1))
        .unwrap();
    store.complete_task(t, now.with_timezone(&Local)).unwrap();
    let mut rt = Runtime::new(
        State::with_storage(Box::new(store)),
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.1);
    choose_period(&mut rt, "range-30");
    rt.frame(0.2);
    rt.frame(1.);
    let metrics = |rt: &Runtime<State>| {
        let vm = &rt.state.dashboard;
        let crate::viewmodel::LoadState::Ready(stats) = &vm.data else {
            panic!("expected dashboard data")
        };
        vm.metrics(stats)
    };
    let totals = metrics(&rt);
    assert_eq!(totals, (20.into(), 1));
    let alpha = |rt: &Runtime<State>, key| rt.presented(key).unwrap().1;
    assert_eq!(alpha(&rt, "date-28"), 0.);
    let [x, y, w, h] = rt.presented("bars-28").unwrap().0;
    rt.pointer_move(x + w * 0.25, y + h - 5.);
    rt.frame(0.016);
    rt.frame(0.04);
    assert_eq!(metrics(&rt), (20.into(), 0));
    assert!((0.01..0.99).contains(&alpha(&rt, "date-28")));
    let mut dimmed = alpha(&rt, "bars-27");
    assert!((0.13..0.99).contains(&dimmed));
    for (offset, index) in [(0.96, 28), (1.04, 29), (0.96, 28), (1.2, 29)] {
        rt.pointer_move(x + w * offset, y + h - 5.);
        rt.frame(0.016);
        assert_eq!(rt.state.dashboard.hovered_index, Some(index));
        let current = alpha(&rt, "bars-27");
        assert!(current <= dimmed + 0.001);
        dimmed = current;
    }
    assert_eq!(metrics(&rt), (0.into(), 1));
    rt.frame(0.3);
    assert_eq!(alpha(&rt, "date-29"), 1.);
    assert_eq!(alpha(&rt, "date-28"), 0.);
    rt.pointer_move(0., 0.);
    rt.frame(0.016);
    assert_eq!(rt.state.dashboard.hovered_index, None);
    assert_eq!(metrics(&rt), totals);
    rt.frame(0.3);
    assert_eq!(alpha(&rt, "bars-27"), 1.);
    assert!(rt.key_warnings().unwrap().is_empty());
}

#[test]
fn grouping_changes_bars_and_preserves_day_range() {
    let mut rt = Runtime::new(
        State::default(),
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.1);
    choose_period(&mut rt, "range-14");
    rt.frame(0.2);
    for (key, group) in [
        ("group-months", Grouping::Months),
        ("group-years", Grouping::Years),
        ("group-days", Grouping::Days),
    ] {
        rt.click(key);
        rt.frame(0.3);
        assert_eq!(rt.state.dashboard.grouping, group);
        let crate::viewmodel::LoadState::Ready(stats) = &rt.state.dashboard.data else {
            panic!()
        };
        let target = format!("open-day-{}", stats[0].date);
        assert_eq!(rt.presented(&target).is_some(), group == Grouping::Days);
        assert_eq!(
            rt.presented("period-chevron").is_some(),
            group == Grouping::Days
        );
        let [x, y, w, h] = rt.presented("bars-0").unwrap().0;
        rt.pointer_move(x + w / 2., y + h / 2.);
        rt.frame(0.2);
        assert_eq!(rt.state.dashboard.hovered_index, Some(0));
    }
    assert_eq!(rt.state.dashboard.range, Period::TwoWeeks);
    assert!(rt.presented("bars-13").is_some());
    assert!(rt.key_warnings().unwrap().is_empty());
}

fn choose_period(rt: &mut Runtime<State>, key: &str) {
    rt.pointer_move(0., 0.);
    rt.frame(0.1);
    let [x, y, w, h] = rt.presented("dashboard-dates").unwrap().0;
    rt.pointer_move(x + w / 2., y + h / 2.);
    rt.frame(0.1);
    rt.frame(0.2);
    let [mx, my, mw, mh] = rt.presented(key).unwrap().0;
    assert!(my >= y + h - 1.);
    rt.pointer_move(x + w / 2., y + h + 1.);
    rt.frame(0.016);
    rt.pointer_move(mx + mw / 2., my + mh / 2.);
    rt.frame(0.016);
    assert!(rt.presented(key).is_some());
    rt.click(key);
    rt.frame(0.2);
    assert!(rt.presented(key).is_none());
}

#[test]
fn currency_selection_only_changes_earnings() {
    use crate::core::storage::Storage;
    use crate::model::{Currency, ItemId, ParamOverride, WorkspaceParams};
    use crate::viewmodel::LoadState;
    use chrono::{Duration, Local, Utc};
    let mut store = crate::storage::memory::MemoryStorage::default();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let start = store.settings().day(Utc::now()).unwrap().start - Duration::hours(3);
    for (i, currency) in [Currency::Usd, Currency::Eur].into_iter().enumerate() {
        let t = store.create_task(p, "Task").unwrap();
        let rate =
            WorkspaceParams::parse_rate(if i == 0 { "20" } else { "32.50" }, currency).unwrap();
        store
            .set_params(ItemId::Task(t), ParamOverride::Custom(rate))
            .unwrap();
        let at = (start + Duration::hours(i as i64)).with_timezone(&Local);
        store.start_work_time(Some(t), at).unwrap();
        store.complete_task(t, at + Duration::hours(1)).unwrap();
    }
    let mut rt = Runtime::new(
        State::with_storage(Box::new(store)),
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.1);
    let totals = |rt: &Runtime<State>| {
        let vm = &rt.state.dashboard;
        let LoadState::Ready(stats) = &vm.data else {
            panic!("expected dashboard data")
        };
        vm.metrics(stats)
    };
    assert_eq!(totals(&rt), (20.into(), 2));
    rt.click("dashboard-currency-trigger");
    rt.frame(0.3);
    rt.click("option1");
    rt.frame(0.3);
    assert_eq!(rt.state.dashboard.currency(), Currency::Eur);
    assert_eq!(totals(&rt), (rust_decimal::Decimal::new(325, 1), 2));
}

#[test]
fn failed_dashboard_load_can_be_retried() {
    let store = crate::storage::memory::MemoryStorage::failing_next_entries_load();
    let mut rt = Runtime::new(
        State::with_storage(Box::new(store)),
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.1);
    assert!(rt.presented("retry-load").is_some());
    rt.click("retry-load");
    rt.frame(0.2);
    rt.frame(0.3);
    assert!(rt.presented("dashboard-chart").is_some());
    assert!(rt.presented("retry-load").is_none());
}
