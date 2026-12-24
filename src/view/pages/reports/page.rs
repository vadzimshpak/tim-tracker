use super::components;
use crate::{state::State, viewmodel::LoadState};
use rune::{El, col};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let page = col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(24.)
        .gap(16.)
        .child(components::header(s, k));
    match &s.reports.data {
        LoadState::Error(error) => page.child(crate::view::components::error_state::render(
            "Could not load report.",
            error,
            k,
        )),
        LoadState::Ready(None) => page,
        LoadState::Ready(Some(report)) => page
            .child(components::filters(s, report, k, overlays))
            .child(components::overview(&s.reports, report, k, overlays))
            .child(components::task_list(&report.rows, k)),
    }
}
