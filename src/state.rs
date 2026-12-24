pub(crate) mod currency;
mod database;
mod editors;
mod exchange;
mod navigation;
mod projects;
pub(crate) mod rate;
mod reports;
mod selection;
mod timer;

use crate::core::storage::Storage;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectsViewModel;
use crate::viewmodel::today::TodayViewModel;
use editors::ProjectEditors;
pub(crate) use editors::RenameDraft;
pub(crate) use navigation::NavigationState;
use selection::SelectionState;

pub struct State {
    pub(crate) selection: SelectionState,
    pub(crate) notice: Option<Notice>,
    pub(crate) editors: ProjectEditors,
    pub(crate) navigation: NavigationState,
    pub(crate) exchange: exchange::RateUpdate,
    pub(crate) confirm_clear_database: bool,
    pub(crate) currency_menu: Option<currency::CurrencyMenu>,
    pub(crate) timezone_picker: rune_kit::ComboboxState,
    pub(crate) dashboard: crate::viewmodel::dashboard::DashboardViewModel,
    pub(crate) projects: ProjectsViewModel,
    pub(crate) reports: crate::viewmodel::reports::ReportsViewModel,
    pub(crate) export: Option<reports::Export>,
    pub(crate) today: TodayViewModel,
    pub(crate) title_earnings: Option<crate::model::Money>,
    storage: Box<dyn Storage>,
}

impl State {
    #[cfg(test)]
    pub(crate) fn test_storage(&self) -> &dyn Storage {
        self.storage.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn test_storage_mut(&mut self) -> &mut dyn Storage {
        self.storage.as_mut()
    }

    #[cfg(test)]
    pub(crate) fn select_test_task(&mut self) {
        let workspace = self.storage.create_workspace("Work").unwrap();
        let project = self.storage.create_project(workspace, "Project").unwrap();
        self.selection.task = Some(self.storage.create_task(project, "Task").unwrap());
    }

    #[cfg(test)]
    pub(crate) fn on_page(page: Page) -> Self {
        let mut state = Self::default();
        state.navigation.page = page;
        state
    }

    pub(crate) fn show_day(&mut self, date: chrono::NaiveDate) {
        self.navigation.page = Page::Today;
        self.today.history = Some(date);
        self.refresh();
    }

    pub(crate) fn show_calendar(&mut self, date: chrono::NaiveDate) {
        let now = self.today.last_tick().unwrap_or_else(chrono::Local::now);
        let Some(day) = self.settings().day(now.to_utc()) else {
            return;
        };
        match crate::viewmodel::today::Calendar::load(self.storage.as_ref(), date, day.date) {
            Ok(mut calendar) => {
                calendar.hover = self.today.calendar.as_ref().and_then(|c| c.hover);
                self.today.calendar = Some(calendar);
            }
            Err(error) => self.report_storage_error(&error),
        }
    }

    pub(crate) fn change_timezone(&mut self, zone: chrono_tz::Tz) {
        if let Err(error) = self.storage.change_timezone(zone, chrono::Utc::now()) {
            self.report_storage_error(&error);
        }
    }

    pub(crate) fn settings(&self) -> crate::model::Settings {
        self.storage.settings()
    }

    pub(crate) fn refresh(&mut self) {
        let now = self.today.last_tick().unwrap_or_else(chrono::Local::now);
        self.refresh_at(now);
    }

    pub(crate) fn refresh_at(&mut self, now: chrono::DateTime<chrono::Local>) {
        if let Err(error) = self.selection.refresh(self.storage.as_ref()) {
            self.selection.clear_details();
            self.report_storage_error(&error);
        }
        let storage = self.storage.as_ref();
        match self.navigation.page {
            Page::Dashboard => self.dashboard.refresh(storage, now.to_utc()),
            Page::Reports => self.reports.refresh(storage, now.to_utc()),
            Page::Projects => self.projects.refresh(storage),
            Page::Today => self.today.refresh_entries(storage, now),
            _ => {}
        }
    }

    fn report_storage_error(&mut self, error: &crate::core::storage::StorageError) {
        self.notice = Some(Notice::new("Storage error", error.to_string()));
    }

    pub(crate) fn with_storage(storage: Box<dyn Storage>) -> Self {
        let mut state = Self::unloaded(storage);
        state.refresh();
        state
    }

    pub(crate) fn unloaded(storage: Box<dyn Storage>) -> Self {
        Self {
            selection: SelectionState::default(),
            notice: None,
            navigation: NavigationState::default(),
            exchange: Default::default(),
            confirm_clear_database: false,
            currency_menu: None,
            timezone_picker: Default::default(),
            editors: ProjectEditors::default(),
            dashboard: Default::default(),
            projects: ProjectsViewModel::default(),
            reports: Default::default(),
            export: None,
            today: TodayViewModel::default(),
            title_earnings: None,
            storage,
        }
    }
}

#[cfg(test)]
impl Default for State {
    fn default() -> Self {
        Self::with_storage(Box::new(crate::storage::memory::MemoryStorage::default()))
    }
}
