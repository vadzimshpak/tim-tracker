use super::{Notice, State};
use crate::view::navigation::Page;

impl State {
    pub(crate) fn clear_database(&mut self) -> bool {
        if self.navigation.page != Page::Settings
            || !std::mem::take(&mut self.confirm_clear_database)
        {
            return false;
        }
        if let Err(error) = self.storage.clear_database() {
            self.report_storage_error(&error);
            return false;
        }
        // Discard any pending rate response so it cannot repopulate the cleared cache.
        self.exchange = Default::default();
        self.currency_menu = None;
        self.timezone_picker = Default::default();
        self.navigation.linked_task = None;
        self.selection = Default::default();
        self.editors = Default::default();
        self.today = Default::default();
        self.projects = Default::default();
        self.dashboard = Default::default();
        self.reports = Default::default();
        self.notice = Some(Notice::new(
            "Database cleared",
            "All data has been deleted and settings have been reset.",
        ));
        true
    }
}
