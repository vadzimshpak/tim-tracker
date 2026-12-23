use super::components::{header::Header, timeline::Timeline, timeline_entries::TimelineEntries};
use crate::core::storage::Storage;
use crate::view::components::spacer::Spacer;
use crate::viewmodel::today::TodayViewModel;
use rune::{El, col};
use rune_kit::Kit;

pub fn render(vm: &TodayViewModel, storage: &dyn Storage, k: &Kit) -> El {
    let now = vm.last_tick().unwrap_or_else(chrono::Local::now);
    let entries = match vm.entries.entries_at(storage, now) {
        Ok(items) => items,
        Err(error) => return rune::text(error.to_string()),
    };
    col()
        .w_full()
        .h_full()
        .px(24.0)
        .padding(8.)
        .child(Header::render(now.date_naive(), vm.elapsed(), k))
        .child(Spacer::render(12.0))
        .child(Timeline::render(&vm.timeline, &entries))
        .child(Spacer::render(12.0))
        .child(
            col()
                .w_full()
                .grow(1.)
                .min_h(0.)
                .child(TimelineEntries::render(&entries)),
        )
}
