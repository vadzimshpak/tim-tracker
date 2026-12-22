use super::card;
use crate::model::workspace::Project;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El};
use rune_kit::{Kit, glyphs};

pub fn render(project: &Project, k: &Kit) -> El {
    card::render(
        &project.title,
        ProjectLevel::Tasks(project.id),
        &glyphs::FOLDER,
        Color::srgb(0xE3AF61),
        k,
    )
    .key(format!("project-{}", project.id.0))
}
