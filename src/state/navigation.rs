use crate::view::navigation::Page;
use rune_kit::shell::PaneState;

pub(crate) struct NavigationState {
    pub page: Page,
    pub sidebar: PaneState,
}

impl Default for NavigationState {
    fn default() -> Self {
        Self {
            page: Page::default(),
            sidebar: PaneState::new(240.0).range(180.0, 400.0),
        }
    }
}
