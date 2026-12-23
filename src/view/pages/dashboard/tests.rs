use crate::state::State;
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
    assert_eq!(rt.state.dashboard.range.days(), 7);
    for days in [14, 30, 7] {
        rt.click(&format!("range-{days}"));
        rt.frame(0.2);
        assert_eq!(rt.state.dashboard.range.days(), days);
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
