use crate::state::State;
use crate::view::navigation::Page;
use rune::{Env, Key, KeyEvent, Mods, Runtime};

#[test]
fn clearing_requires_confirmation_and_cancel_preserves_running_timer() {
    let mut state = State::on_page(Page::Settings);
    state.select_test_task();
    state
        .toggle_timer(crate::viewmodel::today::ClockReading::now())
        .unwrap();
    assert!(!state.clear_database());
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 650.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.1);
    let mut time = 0.1;
    let mut settle = |rt: &mut Runtime<State>| {
        time += 0.5;
        rt.frame(time);
        rt.settle_all();
        rt.frame(time + 0.1);
    };
    for action in ["cancel", "escape", "confirm"] {
        rt.click("clear-database-button");
        settle(&mut rt);
        assert!(rt.presented("clear-irreversible").is_some());
        assert!(rt.presented("clear-timer-warning").is_some());
        assert!(rt.state.today.is_timer_running());
        assert_eq!(rt.state.test_storage().workspaces().unwrap().len(), 1);
        match action {
            "cancel" => {
                rt.click("clear-database-cancel");
            }
            "escape" => {
                rt.key(KeyEvent {
                    key: Key::Escape,
                    mods: Mods::NONE,
                });
            }
            _ => {
                rt.click("clear-database-confirm");
            }
        }
        settle(&mut rt);
        assert!(!rt.state.confirm_clear_database);
    }
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.state.selection.task.is_none());
    assert!(rt.state.test_storage().workspaces().unwrap().is_empty());
    assert!(
        rt.state
            .test_storage()
            .active_work_time()
            .unwrap()
            .is_none()
    );
    assert!(rt.presented("app-toast").is_some());
}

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
fn choose_unified_currency_and_return_to_separate() {
    use crate::model::{Currency, CurrencyDisplay};
    let mut state = State::on_page(Page::Settings);
    state
        .test_storage_mut()
        .save_exchange_rates(crate::core::exchange::sample_rates())
        .unwrap();
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 850.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    let mut t = 0.;
    let mut choose = |rt: &mut Runtime<State>, key: &str, index: &str| {
        for id in [key, index] {
            rt.click(id);
            t += 0.5;
            rt.frame(t);
            rt.settle_all();
            rt.frame(t + 0.1);
        }
    };
    choose(&mut rt, "currency-mode-trigger", "option1");
    assert_eq!(
        rt.state.settings().currency_display,
        CurrencyDisplay::unified(Currency::Usd)
    );
    choose(&mut rt, "currency-base-trigger", "option1");
    assert_eq!(
        rt.state.settings().currency_display,
        CurrencyDisplay::unified(Currency::Eur)
    );
    assert!(rt.presented("fx-USD").is_some());
    choose(&mut rt, "currency-mode-trigger", "option0");
    assert_eq!(
        rt.state.settings().currency_display,
        CurrencyDisplay {
            unified: false,
            base: Currency::Eur
        }
    );
    assert!(rt.presented("exchange-rates").is_none());
    choose(&mut rt, "currency-mode-trigger", "option1");
    assert_eq!(
        rt.state.settings().currency_display.target(),
        Some(Currency::Eur)
    );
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
