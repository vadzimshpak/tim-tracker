use super::components::{
    add_button, breadcrumbs, project_card, rate_dialog, task_row, workspace_card,
};
use crate::model::workspace::{ProjectId, WorkspaceId};
use crate::state::State;
use crate::viewmodel::projects::ProjectLevel;
use rune::{El, ScrollSpec, TextStyle, col, el, text};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    if let Some(draft) = &s.rate {
        rate_dialog::render(draft, k, overlays);
    }
    let level = s.projects;
    let (heading, items) = match level {
        ProjectLevel::Workspaces => ("Workspaces", workspaces(s, k)),
        ProjectLevel::Projects(id) => ("Projects", projects(s, id, k)),
        ProjectLevel::Tasks(id) => ("Tasks", tasks(s, id, false, k)),
        ProjectLevel::Archive(id) => ("Completed tasks", tasks(s, id, true, k)),
    };
    col()
        .w_full()
        .h_full()
        .px(24.)
        .py(16.)
        .gap(16.)
        .children(breadcrumbs::render(level, s.storage.as_ref(), k))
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

fn workspaces(s: &State, k: &Kit) -> El {
    let mut spaces = match s.storage.workspaces() {
        Ok(data) => data,
        Err(e) => return text(e.to_string()),
    };
    spaces.sort_unstable_by_key(|w| w.id.0);
    let cards = spaces
        .iter()
        .map(|w| workspace_card::render(w, s.rename.as_ref(), k));
    grid(cards, "workspace", k)
}

fn projects(s: &State, id: WorkspaceId, k: &Kit) -> El {
    let mut projects = match s.storage.projects_by_workspace(id) {
        Ok(data) => data,
        Err(e) => return text(e.to_string()),
    };
    projects.sort_unstable_by_key(|p| p.id.0);
    let cards = projects.iter().map(|p| project_card::render(p, s, k));
    grid(cards, "project", k)
}

fn tasks(s: &State, id: ProjectId, archived: bool, k: &Kit) -> El {
    let mut tasks = match s.storage.tasks_by_project(id) {
        Ok(data) => data,
        Err(e) => return text(e.to_string()),
    };
    tasks.retain(|task| task.completed == archived);
    if archived && tasks.is_empty() {
        return text("No completed tasks yet")
            .key("archive-empty")
            .color(k.c.text_muted);
    }
    tasks.sort_unstable_by_key(|t| t.id.0);
    let rows = tasks.iter().map(|task| task_row::render(task, s, k));
    col()
        .w_full()
        .gap(8.)
        .children(rows)
        .children((!archived).then(|| add_button::render("task", 48., k)))
}

fn grid(cards: impl Iterator<Item = El>, kind: &str, k: &Kit) -> El {
    el().w_full()
        .auto_fill_columns(194.)
        .gap(12.)
        .children(cards)
        .child(add_button::render(kind, 108., k))
}
