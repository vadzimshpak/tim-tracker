use crate::state::State;
use crate::view::navigation::Page;
use rune::{Env, Key, KeyEvent, Mods, Runtime};

#[test]
fn search_selects_a_working_zone_and_locks_while_tracking() {
    let mut state = State::on_page(Page::Settings);
    state.select_test_task();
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
fn timezone_hint_wraps_when_the_window_narrows() {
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
    assert!(rt.presented("timezone-status").is_none());
    let wide = rt.presented("timezone-hint").unwrap().0;
    rt.set_viewport((560., 650.), 1.);
    rt.frame(0.2);
    rt.frame(0.3);
    let [x, y, width, height] = rt.presented("timezone-hint").unwrap().0;
    let [_, top, _, picker_height] = rt.presented("timezone-value-trigger").unwrap().0;
    let [_, label_top, _, label_height] = rt.presented("timezone-label").unwrap().0;
    assert!(label_top + label_height <= top);
    assert!(y >= top + picker_height);
    assert!(width < wide[2] && x + width <= 560.);
    assert!(height > wide[3]);
}
