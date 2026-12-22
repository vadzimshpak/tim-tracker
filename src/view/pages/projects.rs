use crate::core::storage::Storage;
use crate::model::workspace::{ProjectId, WorkspaceId};
use crate::state::State;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, Cursor, El, Icon, ScrollSpec, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

const WORKSPACE: Icon = Icon {
    name: "workspace-grid",
    view: 16.0,
    body: r#"<path d="M2 2h5v5H2zM9 2h5v5H9zM2 9h5v5H2zM9 9h5v5H9z" fill="currentColor"/>"#,
};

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
        .children(breadcrumbs(level, storage, k))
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
    let cards = spaces.into_iter().map(|w| {
        card(&w.title, ProjectLevel::Projects(w.id), k).key(format!("workspace-{}", w.id.0))
    });
    grid(cards, "workspace", k)
}

fn projects(storage: &dyn Storage, id: WorkspaceId, k: &Kit) -> El {
    let mut projects = storage.projects_by_workspace(id);
    projects.sort_unstable_by_key(|p| p.id.0);
    let cards = projects
        .into_iter()
        .map(|p| card(&p.title, ProjectLevel::Tasks(p.id), k).key(format!("project-{}", p.id.0)));
    grid(cards, "project", k)
}

fn tasks(storage: &dyn Storage, id: ProjectId, k: &Kit) -> El {
    let mut tasks = storage.tasks_by_project(id);
    tasks.sort_unstable_by_key(|t| t.id.0);
    let rows = tasks
        .into_iter()
        .map(|task| task_row(&task.title, k).key(format!("task-{}", task.id.0)));
    col()
        .w_full()
        .gap(8.)
        .children(rows)
        .child(add_button("task", 48., k))
}

fn grid(cards: impl Iterator<Item = El>, kind: &str, k: &Kit) -> El {
    el().w_full()
        .auto_fill_columns(194.)
        .gap(12.)
        .children(cards)
        .child(add_button(kind, 108., k))
}

fn navigate(element: El, level: ProjectLevel) -> El {
    element
        .cursor(Cursor::Pointer)
        .role("button")
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.projects = level;
            tx.instant();
        })
}

fn breadcrumbs(level: ProjectLevel, storage: &dyn Storage, k: &Kit) -> Option<El> {
    let (workspace_id, project) = match level {
        ProjectLevel::Workspaces => return None,
        ProjectLevel::Projects(id) => (id, None),
        ProjectLevel::Tasks(id) => {
            let project = storage.project(id)?;
            (project.workspace_id, Some(project))
        }
    };
    let workspace = storage.workspace(workspace_id)?;
    let link = |title: &str| {
        text(title.to_owned())
            .font(k.ty.body)
            .color(k.c.text_muted)
            .truncate_fade()
    };
    let arrow = || icon(&glyphs::CHEVRON_RIGHT, 14.).color(k.c.text_faint);
    let root = navigate(link("Workspaces"), ProjectLevel::Workspaces).key("back-workspaces");
    let path = row()
        .key("projects-path")
        .w_full()
        .items_center()
        .gap(8.)
        .child(root)
        .child(arrow());
    let name = link(&workspace.title).key("back-projects");
    Some(if let Some(p) = project {
        path.child(navigate(name, ProjectLevel::Projects(workspace_id)))
            .child(arrow())
            .child(link(&p.title).color(k.c.text_base))
    } else {
        path.child(name.color(k.c.text_base))
    })
}

fn card(title: &str, target: ProjectLevel, k: &Kit) -> El {
    let (glyph, accent) = if matches!(target, ProjectLevel::Projects(_)) {
        (&WORKSPACE, Color::srgb(0x899CFF))
    } else {
        (&glyphs::FOLDER, Color::srgb(0xE3AF61))
    };
    let badge = el()
        .size(32., 32.)
        .radius(8.)
        .center()
        .fill(accent.alpha(0.14))
        .child(icon(glyph, 18.).color(accent));
    let top = row()
        .w_full()
        .items_center()
        .child(badge)
        .child(el().grow(1.))
        .child(icon(&glyphs::CHEVRON_RIGHT, 16.).color(k.c.text_muted));
    let face = col()
        .min_w(0.)
        .h(108.)
        .padding(16.)
        .gap(16.)
        .radius(10.)
        .fill(k.c.surface_raised)
        .hover(k.c.surface_raised_hover)
        .border_gradient(1., k.c.border_base, k.c.border_muted)
        .child(top)
        .child(
            text(title.to_owned())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .truncate_fade(),
        );
    navigate(face, target)
}

fn task_row(title: &str, k: &Kit) -> El {
    row()
        .w_full()
        .h(48.)
        .items_center()
        .gap(12.)
        .px(16.)
        .radius(8.)
        .fill(k.c.surface_raised)
        .border(1., k.c.border_muted)
        .child(icon(&glyphs::FILE_TEXT, 16.).color(k.c.text_muted))
        .child(
            text(title.to_owned())
                .font(k.ty.body)
                .color(k.c.text_base)
                .truncate_fade(),
        )
}

fn add_button(kind: &str, height: f32, k: &Kit) -> El {
    let key = format!("add-{kind}");
    row()
        .key(key.clone())
        .h(height)
        .center()
        .gap(8.)
        .radius(10.)
        .fill(k.c.surface_weak)
        .hover(k.c.surface_hover)
        .border(1., k.c.border_base)
        .cursor(Cursor::Pointer)
        .role("button")
        .child(icon(&glyphs::PLUS, 18.).color(k.c.text_base))
        .child(
            text(format!("Add {kind}"))
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Err(error) = s.projects.add(s.storage.as_mut()) {
                eprintln!("Could not add item: {error:?}");
                return;
            }
            tx.instant();
            tx.scroll_into_view(key.clone());
        })
}

#[cfg(test)]
mod tests;
