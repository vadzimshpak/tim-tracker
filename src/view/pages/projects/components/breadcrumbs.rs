use super::navigation::navigate;
use crate::core::storage::Storage;
use crate::state::State;
use crate::viewmodel::projects::ProjectLevel;
use rune::{El, Icon, Tx, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

static ARCHIVE: Icon = Icon {
    name: "project-archive",
    view: 16.0,
    body: r#"<path d="M1.5 2h13v3.5h-13zM2.5 5.5V14h11V5.5M6.5 8.5h3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub fn render(level: ProjectLevel, storage: &dyn Storage, k: &Kit) -> Option<El> {
    let (workspace_id, project) = match level {
        ProjectLevel::Workspaces => return None,
        ProjectLevel::Projects(id) => (id, None),
        ProjectLevel::Tasks(id) | ProjectLevel::Archive(id) => {
            let project = match storage.project(id) {
                Ok(value) => value?,
                Err(e) => return Some(text(e.to_string())),
            };
            (project.workspace_id, Some(project))
        }
    };
    let workspace = match storage.workspace(workspace_id) {
        Ok(value) => value?,
        Err(e) => return Some(text(e.to_string())),
    };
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
            .child(link(&p.title).key("project-name").color(k.c.text_base))
            .child(el().grow(1.))
            .child(archive_button(
                p.id,
                matches!(level, ProjectLevel::Archive(_)),
                k,
            ))
    } else {
        path.child(name.color(k.c.text_base))
    })
}

fn archive_button(id: crate::model::workspace::ProjectId, open: bool, k: &Kit) -> El {
    let (label, target, color) = if open {
        (
            "Show active tasks",
            ProjectLevel::Tasks(id),
            k.c.text_accent,
        )
    } else {
        (
            "Show completed tasks",
            ProjectLevel::Archive(id),
            k.c.text_muted,
        )
    };
    IconButton::from_el(icon(&ARCHIVE, 17.).color(color))
        .variant(IconButtonVariant::Ghost)
        .size_px(32., 32.)
        .label(label)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.projects = target;
            tx.instant();
        })
        .build(k)
        .key("toggle-archive")
}
