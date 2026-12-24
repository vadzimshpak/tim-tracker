use super::components::{
    add_button, breadcrumbs, project_card, rate_dialog, task_row, workspace_card,
};
use crate::model::{Task, WorkspaceParams};
use crate::state::State;
use crate::view::components::error_state;
use crate::viewmodel::LoadState;
use crate::viewmodel::projects::{ProjectData, ProjectLevel};
use rune::{El, ScrollSpec, TextStyle, col, el, text};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    if let Some(draft) = &s.editors.rate {
        rate_dialog::render(draft, k, overlays);
    }
    let level = s.projects.level;
    let data = match &s.projects.data {
        LoadState::Ready(data) => data,
        LoadState::Error(error) => {
            return error_state::render("Could not load projects.", error, k);
        }
    };
    let (heading, items) = match data {
        ProjectData::Workspaces(spaces) => (
            "Workspaces",
            grid(
                spaces
                    .iter()
                    .map(|w| workspace_card::render(w, s.editors.rename.as_ref(), k)),
                "workspace",
                k,
            ),
        ),
        ProjectData::Projects {
            workspace,
            projects,
        } => (
            "Projects",
            grid(
                projects
                    .iter()
                    .map(|p| project_card::render(p, workspace.params, s, k)),
                "project",
                k,
            ),
        ),
        ProjectData::Tasks {
            workspace,
            project,
            tasks,
        } => {
            let archived = matches!(level, ProjectLevel::Archive(_));
            let heading = if archived { "Completed tasks" } else { "Tasks" };
            (
                heading,
                task_list(
                    s,
                    tasks,
                    project.params.resolve(workspace.params),
                    archived,
                    k,
                ),
            )
        }
    };
    col()
        .w_full()
        .h_full()
        .px(24.)
        .py(16.)
        .gap(16.)
        .children(breadcrumbs::render(level, data, k))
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

fn task_list(s: &State, tasks: &[Task], parent: WorkspaceParams, archived: bool, k: &Kit) -> El {
    if archived && tasks.is_empty() {
        return text("No completed tasks yet")
            .key("archive-empty")
            .color(k.c.text_muted);
    }
    let rows = tasks.iter().map(|task| {
        let item = task_row::render(task, parent, s, k);
        if s.navigation.linked_task == Some(task.id) {
            el().key("linked-task")
                .w_full()
                .radius(10.)
                .padding(2.)
                .border(1., k.c.text_accent)
                .child(item)
        } else {
            item
        }
    });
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
