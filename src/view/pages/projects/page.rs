use super::components::{add_button, breadcrumbs, project_card, task_row, workspace_card};
use crate::core::storage::Storage;
use crate::model::workspace::{ProjectId, WorkspaceId};
use crate::viewmodel::projects::ProjectLevel;
use rune::{El, ScrollSpec, TextStyle, col, el, text};
use rune_kit::Kit;

pub fn render(level: ProjectLevel, storage: &dyn Storage, k: &Kit) -> El {
    let (heading, items) = match level {
        ProjectLevel::Workspaces => ("Workspaces", workspaces(storage, k)),
        ProjectLevel::Projects(id) => ("Projects", projects(storage, id, k)),
        ProjectLevel::Tasks(id) => ("Tasks", tasks(storage, id, k)),
    };
    col()
        .w_full()
        .h_full()
        .px(24.)
        .py(16.)
        .gap(16.)
        .children(breadcrumbs::render(level, storage, k))
        .child(
            text(heading)
                .key("projects-heading")
                .font(TextStyle {
                    size: 22.,
                    line_height: 28.,
                    ..k.ty.body_medium
                })
                .color(k.c.text_base),
        )
        .child(
            col()
                .key(format!("items-{level:?}"))
                .w_full()
                .grow(1.)
                .min_h(0.)
                .scroll(ScrollSpec::default())
                .child(items),
        )
}

fn workspaces(storage: &dyn Storage, k: &Kit) -> El {
    let mut spaces = storage.workspaces();
    spaces.sort_unstable_by_key(|w| w.id.0);
    let cards = spaces.into_iter().map(|w| workspace_card::render(w, k));
    grid(cards, "workspace", k)
}

fn projects(storage: &dyn Storage, id: WorkspaceId, k: &Kit) -> El {
    let mut projects = storage.projects_by_workspace(id);
    projects.sort_unstable_by_key(|p| p.id.0);
    let cards = projects.into_iter().map(|p| project_card::render(p, k));
    grid(cards, "project", k)
}

fn tasks(storage: &dyn Storage, id: ProjectId, k: &Kit) -> El {
    let mut tasks = storage.tasks_by_project(id);
    tasks.sort_unstable_by_key(|t| t.id.0);
    let rows = tasks.into_iter().map(|task| task_row::render(task, k));
    col()
        .w_full()
        .gap(8.)
        .children(rows)
        .child(add_button::render("task", 48., k))
}

fn grid(cards: impl Iterator<Item = El>, kind: &str, k: &Kit) -> El {
    el().w_full()
        .auto_fill_columns(194.)
        .gap(12.)
        .children(cards)
        .child(add_button::render(kind, 108., k))
}
