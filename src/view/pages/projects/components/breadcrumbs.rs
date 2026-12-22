use super::navigation::navigate;
use crate::core::storage::Storage;
use crate::viewmodel::projects::ProjectLevel;
use rune::{El, icon, row, text};
use rune_kit::{Kit, glyphs};

pub fn render(level: ProjectLevel, storage: &dyn Storage, k: &Kit) -> Option<El> {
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
