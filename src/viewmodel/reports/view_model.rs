use crate::core::storage::{Storage, StorageError, StorageResult, WorkTimeFilter, WorkTimeScope};
use crate::model::report::ReportData;
use crate::reports;
use crate::viewmodel::LoadState;
use chrono::{DateTime, Datelike, Months, NaiveDate, Utc};
use std::sync::Arc;

#[derive(Default)]
pub struct ReportsViewModel {
    pub month: Option<NaiveDate>,
    pub current: Option<NaiveDate>,
    pub choices: Vec<(String, WorkTimeScope)>,
    pub scope: Option<WorkTimeScope>,
    pub menu: bool,
    pub chart_currency: Option<crate::model::Currency>,
    pub chart_menu: bool,
    pub data: LoadState<Option<Arc<ReportData>>>,
}

impl ReportsViewModel {
    pub fn refresh(&mut self, storage: &dyn Storage, now: DateTime<Utc>) {
        self.menu = false;
        self.chart_menu = false;
        self.data = self
            .load(storage, now)
            .map(|data| Some(Arc::new(data)))
            .into();
    }

    fn load(&mut self, storage: &dyn Storage, now: DateTime<Utc>) -> StorageResult<ReportData> {
        let today = storage
            .settings()
            .day(now)
            .ok_or(StorageError::InvalidDay)?
            .date;
        let current = today.with_day(1).ok_or(StorageError::InvalidDay)?;
        if self.month == self.current {
            self.month = Some(current);
        }
        self.current = Some(current);
        let from = self.month.unwrap_or(current).min(current);
        self.month = Some(from);
        let to = from
            .checked_add_months(Months::new(1))
            .and_then(|d| d.pred_opt())
            .ok_or(StorageError::InvalidDay)?
            .min(today);
        self.choices = vec![("All projects".into(), WorkTimeScope::All)];
        let mut workspaces = storage.workspaces()?;
        workspaces.sort_by_key(|w| w.id.0);
        let mut labels = std::collections::HashSet::new();
        for workspace in workspaces {
            let mut projects = storage.projects_by_workspace(workspace.id)?;
            projects.sort_by_key(|p| p.id.0);
            for project in projects {
                let mut label = format!("{} / {}", workspace.title, project.title);
                while !labels.insert(label.clone()) {
                    label.push_str(&format!(" (#{})", project.id.0));
                }
                self.choices
                    .push((label, WorkTimeScope::Project(project.id)));
            }
        }
        let (label, scope) = self
            .choices
            .iter()
            .find(|(_, id)| Some(*id) == self.scope)
            .unwrap_or(&self.choices[0]);
        reports::build(
            storage,
            WorkTimeFilter {
                from,
                to,
                scope: *scope,
            },
            label.clone(),
            now,
        )
    }
}
