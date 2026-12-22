use crate::core::storage::Storage;
use crate::view::components::spacer::Spacer;
use crate::view::components::timeline::Timeline;
use crate::view::components::timeline_entries::TimelineEntries;
use crate::view::components::today_header::TodayHeader;
use crate::viewmodel::today::TodayViewModel;
use rune::{El, col};
use rune_kit::Kit;

pub fn render(vm: &TodayViewModel, storage: &dyn Storage, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .px(24.0)
        .padding(8.)
        .child(TodayHeader::render(vm.is_timer_running(), k))
        .child(Spacer::render(12.0))
        .child(Timeline::render(&vm.timeline))
        .child(Spacer::render(12.0))
        .child(TimelineEntries::render(vm.entries.today_titles(storage)))
}

#[test]
fn timer_button_toggles_without_recording_work() {
    use rune::{Env, Runtime};

    let mut state = crate::init();
    state.page = crate::Page::Today;
    let mut rt = Runtime::new(
        state,
        crate::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.02);
    let [x, y, w, _] = rt.presented("timeline-play").unwrap().0;
    let [left, top, width, _] = rt.presented("timeline-viewport").unwrap().0;
    assert!(y < top && (x + w - left - width).abs() < 1.);
    assert!(!rt.state.today.is_timer_running());
    rt.click("timeline-play");
    rt.frame(0.1);
    assert!(rt.state.today.is_timer_running());
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.state.storage.today().is_none());
}

#[test]
fn returning_to_today_preserves_timer_and_timeline() {
    use rune::{Env, Runtime};

    let mut state = crate::init();
    state.page = crate::Page::Today;
    state.today.timeline.scroll(2.0);
    state.today.timeline.zoom(2.0);
    let mut rt = Runtime::new(
        state,
        crate::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.click("timeline-play");
    rt.frame(0.1);
    rt.click("projects");
    rt.frame(0.2);
    assert_eq!(rt.state.page, crate::Page::Projects);
    rt.click("today");
    rt.frame(0.3);
    assert_eq!(rt.state.page, crate::Page::Today);
    assert!(rt.state.today.is_timer_running());
    assert_eq!(rt.state.today.timeline.selected_minute(), 14 * 60 + 10);
    assert_eq!(rt.state.today.timeline.visible_minutes(), 120);
}
