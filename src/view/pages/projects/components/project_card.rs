use super::card;
use super::rename;
use crate::model::workspace::{ItemId, Project};
use crate::state::RenameDraft;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El};
use rune_kit::{Kit, glyphs};

pub fn render(project: &Project, draft: Option<&RenameDraft>, k: &Kit) -> El {
    let item = ItemId::Project(project.id);
    card::render(
        rename::Title::new(item, &project.title, draft),
        ProjectLevel::Tasks(project.id),
        &glyphs::FOLDER,
        Color::srgb(0xE3AF61),
        k,
    )
    .key(format!("project-{}", project.id.0))
}
