use super::rename;
use super::{card, rate_button};
use crate::model::workspace::{ItemId, Workspace};
use crate::state::RenameDraft;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El, Icon};
use rune_kit::Kit;

const WORKSPACE: Icon = Icon {
    name: "workspace-grid",
    view: 16.0,
    body: r#"<path d="M2 2h5v5H2zM9 2h5v5H9zM2 9h5v5H2zM9 9h5v5H9z" fill="currentColor"/>"#,
};

pub fn render(workspace: &Workspace, draft: Option<&RenameDraft>, k: &Kit) -> El {
    let item = ItemId::Workspace(workspace.id);
    card::render(
        rename::Title::new(item, &workspace.title, draft),
        ProjectLevel::Projects(workspace.id),
        Some(rate_button::render(item, &workspace.params, k)),
        &WORKSPACE,
        Color::srgb(0x899CFF),
        k,
    )
    .key(format!("workspace-{}", workspace.id.0))
}
