use crate::state::State;
use crate::view::navigation::Page;
use rune::El;

use crate::view::pages::dashboard;
use crate::view::pages::projects;
use crate::view::pages::reports;
use crate::view::pages::settings;
use crate::view::pages::today;

pub fn render(s: &State, k: &rune_kit::Kit, overlays: &mut Vec<El>) -> El {
    if s.data_unavailable && matches!(s.navigation.page, Page::Projects | Page::Today) {
        return rune::text("Could not load data. Reopen this page to retry.");
    }
    match s.navigation.page {
        Page::Dashboard => dashboard::render().key("page-dashboard"),
        Page::Today => today::render(&s.today, k).key("page-today"),
        Page::Projects => projects::render(s, k, overlays).key("page-projects"),
        Page::Reports => reports::render().key("page-reports"),
        Page::Settings => settings::render().key("page-settings"),
    }
}

#[test]
fn switching_pages_preserves_element_identity() {
    use rune::{Env, Runtime};

    let mut rt = Runtime::new(
        State::default(),
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    for (i, page) in [
        Page::Today,
        Page::Projects,
        Page::Reports,
        Page::Settings,
        Page::Today,
        Page::Dashboard,
    ]
    .into_iter()
    .enumerate()
    {
        rt.update(|s, tx| {
            s.navigation.page = page;
            tx.instant();
        });
        rt.frame((i + 1) as f64);
        let warnings = rt.key_warnings().unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
    }
}
