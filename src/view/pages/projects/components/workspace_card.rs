use super::card;
use crate::model::workspace::Workspace;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El, Icon};
use rune_kit::Kit;

const WORKSPACE: Icon = Icon {
    name: "workspace-grid",
    view: 16.0,
    body: r#"<path d="M2 2h5v5H2zM9 2h5v5H9zM2 9h5v5H2zM9 9h5v5H9z" fill="currentColor"/>"#,
};

pub fn render(workspace: &Workspace, k: &Kit) -> El {
    card::render(
        &workspace.title,
        ProjectLevel::Projects(workspace.id),
        &WORKSPACE,
        Color::srgb(0x899CFF),
        k,
    )
    .key(format!("workspace-{}", workspace.id.0))
}
