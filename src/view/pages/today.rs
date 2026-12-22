use crate::State;
use crate::view::components::spacer::Spacer;
use crate::view::components::timeline::Timeline;
use crate::view::components::timeline_entries::TimelineEntries;
use crate::view::components::today_header::TodayHeader;
use rune::{El, col};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .px(24.0)
        .padding(8.)
        .child(TodayHeader::render(s.timer_running, k))
        .child(Spacer::render(12.0))
        .child(Timeline::render(&s.timeline_vm))
        .child(Spacer::render(12.0))
        .child(TimelineEntries::render(
            s.timeline_entries_vm.today_titles(s.storage.as_ref()),
        ))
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
    assert!(!rt.state.timer_running);
    rt.click("timeline-play");
    rt.frame(0.1);
    assert!(rt.state.timer_running);
    rt.click("timeline-play");
    rt.frame(0.2);
    assert!(!rt.state.timer_running);
    assert!(rt.state.storage.today().is_none());
}
