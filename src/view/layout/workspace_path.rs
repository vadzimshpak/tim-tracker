use crate::model::workspace::WorkspaceParams;
use crate::view::components::hourly_rate;
use rune::{El, row, text};
use rune_kit::Kit;

pub fn render(path: Option<[&str; 3]>, rate: Option<&WorkspaceParams>, k: &Kit) -> El {
    let [workspace, project, task] = path.unwrap_or(["Workspace", "Project", "Task"]);
    let separator = || text("›").color(k.c.text_muted);
    row()
        .key("workspace-path")
        .items_center()
        .gap(8.0)
        .shrink()
        .min_w(0.0)
        .child(segment(workspace, k))
        .child(separator())
        .child(segment(project, k))
        .child(separator())
        .child(segment(task, k).font(k.ty.body_medium).color(k.c.text_base))
        .children(rate.map(|params| {
            hourly_rate::render(hourly_rate::label(params.hourly_rate), k).key("selected-task-rate")
        }))
}

fn segment(title: &str, k: &Kit) -> El {
    text(title.to_owned())
        .font(k.ty.body)
        .color(k.c.text_muted)
        .truncate_fade()
}
