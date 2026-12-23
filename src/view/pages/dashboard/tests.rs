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
    let mut rt = Runtime::new(
        State::default(),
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
    let days = Period::ThirtyDays.demo(chrono::Utc::now().date_naive());
    let totals = rt.state.dashboard.metrics(&days);
    let alpha = |rt: &Runtime<State>, key| rt.presented(key).unwrap().1;
    assert_eq!(alpha(&rt, "date-28"), 0.);
    let [x, y, w, h] = rt.presented("bars-28").unwrap().0;
    rt.pointer_move(x + w * 0.25, y + h - 5.);
    rt.frame(0.016);
    rt.frame(0.04);
    assert_eq!(rt.state.dashboard.metrics(&days), (190, 5));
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
    assert_eq!(rt.state.dashboard.metrics(&days), (75, 4));
    rt.frame(0.3);
    assert_eq!(alpha(&rt, "date-29"), 1.);
    assert_eq!(alpha(&rt, "date-28"), 0.);
    rt.pointer_move(0., 0.);
    rt.frame(0.016);
    assert_eq!(rt.state.dashboard.hovered_index, None);
    assert_eq!(rt.state.dashboard.metrics(&days), totals);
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
