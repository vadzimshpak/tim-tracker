use crate::state::State;
use crate::viewmodel::dashboard::Period;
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
    let initial = rt.presented("daily-bars").unwrap().0[2];
    assert_eq!(rt.state.dashboard.range, Period::Week);
    rt.click("range-month");
    rt.frame(0.15);
    assert_eq!(rt.state.dashboard.range, Period::CurrentMonth);
    for (days, period) in [
        (14, Period::TwoWeeks),
        (30, Period::ThirtyDays),
        (7, Period::Week),
    ] {
        rt.click(&format!("range-{days}"));
        rt.frame(0.2);
        assert_eq!(rt.state.dashboard.range, period);
        assert!(rt.presented(&format!("date-{}", days - 1)).is_some());
    }
    rt.click("range-30");
    rt.set_viewport((560., 650.), 1.);
    rt.frame(0.3);
    rt.frame(1.0);
    rt.frame(1.1);
    let narrow = rt.presented("daily-bars").unwrap().0[2];
    assert!(narrow > 80. && narrow < initial);
    let viewport = rt.presented("daily-chart").unwrap().0[2];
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
    rt.click("range-30");
    rt.frame(0.2);
    rt.frame(1.);
    assert!(rt.presented("date-28").is_none());
    for i in [28, 29] {
        let [x, y, w, h] = rt.presented(&format!("bars-{i}")).unwrap().0;
        rt.pointer_move(x + w * 0.25, y + h - 5.);
        rt.frame(1.1);
        assert_eq!(rt.state.dashboard.hovered_day, Some(i));
        assert!(rt.presented(&format!("date-{i}")).is_some());
    }
    rt.pointer_move(0., 0.);
    rt.frame(2.);
    assert_eq!(rt.state.dashboard.hovered_day, None);
    assert!(rt.presented("date-28").is_none());
    assert!(rt.presented("date-29").is_some());
    assert!(rt.key_warnings().unwrap().is_empty());
}
