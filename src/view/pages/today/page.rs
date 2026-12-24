use super::components::{header::Header, timeline::Timeline, timeline_entries::TimelineEntries};
use crate::view::components::error_state;
use crate::view::components::spacer::Spacer;
use crate::viewmodel::LoadState;
use crate::viewmodel::today::TodayViewModel;
use rune::{El, col};
use rune_kit::Kit;

pub fn render(vm: &TodayViewModel, k: &Kit, overlays: &mut Vec<El>) -> El {
    let date = vm
        .history
        .or(vm.timeline.day.map(|day| day.date))
        .unwrap_or_else(|| chrono::Utc::now().date_naive());
    let (timeline, list) = match &vm.entries {
        LoadState::Ready(entries) => (
            Timeline::render(&vm.timeline, &entries.items),
            TimelineEntries::render(&entries.items, &entries.summary, vm.history.is_none()),
        ),
        LoadState::Error(error) => (
            Timeline::render(&vm.timeline, &[]),
            error_state::render("Could not load work entries.", error, k),
        ),
    };
    col()
        .w_full()
        .h_full()
        .px(24.0)
        .padding(8.)
        .child(Header::render(date, vm, k, overlays))
        .child(Spacer::render(12.0))
        .child(timeline)
        .child(Spacer::render(12.0))
        .child(col().w_full().grow(1.).min_h(0.).child(list))
}
