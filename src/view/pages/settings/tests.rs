use crate::state::State;
use crate::view::navigation::Page;
use rune::{Env, Key, KeyEvent, Mods, Runtime};

#[test]
fn search_selects_a_working_zone_and_locks_while_tracking() {
    let state = State::on_page(Page::Settings);
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.1);
    rt.click("timezone-value-trigger");
    rt.frame(0.2);
    assert!(rt.state.timezone_picker.is_open());
    for key in [Key::Text("Asia/Kathmandu".into()), Key::Enter] {
        rt.key(KeyEvent {
            key,
            mods: Mods::NONE,
        });
        rt.frame(0.3);
    }
    assert_eq!(rt.state.settings().timezone, chrono_tz::Asia::Kathmandu);
    rt.click("today");
    rt.frame(0.4);
    rt.click("timeline-play");
    rt.frame(0.5);
    rt.click("settings");
    rt.frame(0.6);
    assert!(rt.state.today.is_timer_running());
    rt.click("timezone-value-trigger");
    rt.frame(0.7);
    assert!(!rt.state.timezone_picker.is_open());
}

#[test]
fn timezone_text_wraps_when_the_window_narrows() {
    let mut state = State::on_page(Page::Settings);
    state.change_timezone(chrono_tz::America::Argentina::Buenos_Aires);
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1400., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.1);
    let labels = ["timezone-status", "timezone-hint"];
    let wide = labels.map(|key| rt.presented(key).unwrap().0);
    rt.set_viewport((560., 650.), 1.);
    rt.frame(0.2);
    rt.frame(0.3);
    for (key, original) in labels.into_iter().zip(wide) {
        let [x, _, width, height] = rt.presented(key).unwrap().0;
        assert!(
            width < original[2] && x + width <= 560.,
            "{key} exceeds available width"
        );
        assert!(height > original[3], "{key} did not wrap");
    }
}
