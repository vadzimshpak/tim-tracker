use rune::{El, Icon};
use rune_kit::{Kit, Sidebar, SidebarRow, glyphs};
use crate::{Page, State};

pub fn render(s: &State, k: &Kit) -> El {
    Sidebar::new()
        .label("Navigation")
        .row_gap(4.0)
        .child(render_sidebar_row(s, "Dashboard", &Page::Dashboard, &glyphs::EYE, k))
        .child(render_sidebar_row(s, "Today", &Page::Today, &glyphs::EYE, k))
        .child(render_sidebar_row(s, "Projects", &Page::Projects, &glyphs::FOLDER, k))
        .footer(render_sidebar_row(s, "Settings", &Page::Settings, &glyphs::STAR, k))
        .build(k)
}

fn render_sidebar_row(
    s: &State,
    label: &str,
    page: &'static Page,
    icon: &'static Icon,
    kit: &Kit,
) -> El {
    SidebarRow::new(label)
        .selected(s.page == *page)
        .on_select(|s: &mut State, tx| {
            tx.instant();
            s.page = page.clone();
        })
        .icon(icon)
        .build(kit)
        .key(label.to_lowercase())
}