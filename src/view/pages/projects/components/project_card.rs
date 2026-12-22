use super::rename;
use super::{card, rate_button};
use crate::model::workspace::{ItemId, Project};
use crate::state::State;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El};
use rune_kit::{Kit, glyphs};

pub fn render(project: &Project, s: &State, k: &Kit) -> El {
    let item = ItemId::Project(project.id);
    card::render(
        rename::Title::new(item, &project.title, s.rename.as_ref()),
        ProjectLevel::Tasks(project.id),
        s.storage
            .project_params(project.id)
            .map(|p| rate_button::render(item, p, k)),
        &glyphs::FOLDER,
        Color::srgb(0xE3AF61),
        k,
    )
    .key(format!("project-{}", project.id.0))
}
