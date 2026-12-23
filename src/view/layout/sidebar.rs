mod icons;

use crate::state::State;
use crate::view::navigation::Page;
use rune::{Color, El, TextStyle, icon};
use rune_kit::{Kit, Sidebar, SidebarRow};

pub fn render(s: &State, k: &Kit) -> El {
    Sidebar::new()
        .label("Navigation")
        .row_gap(5.)
        .child(render_sidebar_row(s, Page::Dashboard, k))
        .child(render_sidebar_row(s, Page::Today, k))
        .child(render_sidebar_row(s, Page::Projects, k))
        .footer(render_sidebar_row(s, Page::Settings, k))
        .build(k)
}

fn render_sidebar_row(s: &State, page: Page, k: &Kit) -> El {
    let (label, glyph, dark, light) = match page {
        Page::Dashboard => ("Dashboard", &icons::DASHBOARD, 0x82AEFF, 0x3264C8),
        Page::Today => ("Today", &icons::TODAY, 0x48D5A0, 0x087952),
        Page::Projects => ("Projects", &icons::PROJECTS, 0xF5BA62, 0xA45B08),
        Page::Settings => ("Settings", &icons::SETTINGS, 0xB6A1F9, 0x7351B9),
    };
    let accent = Color::srgb(if k.dark { dark } else { light });
    let selected = s.page == page;
    let row = SidebarRow::new(label)
        .selected(selected)
        .height(k.text_size(36.))
        .title_style(TextStyle {
            weight: if selected { 600. } else { 500. },
            ..k.ty.ui
        })
        .avatar(icon(glyph, k.text_size(16.)).color(accent))
        .on_select(move |s: &mut State, tx| {
            tx.instant();
            s.page = page;
        })
        .build(k)
        .key(label.to_lowercase())
        .gap(10.)
        .radius(8.);
    if selected {
        row.fill(accent.alpha(0.14))
    } else {
        row
    }
}
