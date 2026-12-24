mod icons;

use crate::state::State;
use crate::view::navigation::Page;
use rune::{Color, El, TextStyle, Tx, icon};
use rune_kit::{IconButton, IconButtonVariant, Kit, Sidebar, SidebarRow};

pub(crate) fn install_icons() {
    rune::text::set_icon_swap(Some(|glyph| {
        (glyph.name == rune_kit::shell::SIDEBAR.name).then_some(&icons::TOGGLE)
    }));
}

pub fn render(s: &State, k: &Kit) -> El {
    navigation(s, k, false).build(k)
}

pub fn compact(s: &State, k: &Kit) -> El {
    navigation(s, k, true)
        .inset(6.)
        .build(k)
        .key("compact-navigation")
        .w(k.text_size(36.) + 12.)
        .pt(6.)
        .fill(k.c.bg_deep)
}

fn navigation(s: &State, k: &Kit, compact: bool) -> Sidebar {
    let item = |page| render_sidebar_row(s, page, k, compact);
    Sidebar::new()
        .label("Navigation")
        .row_gap(5.)
        .child(item(Page::Dashboard))
        .child(item(Page::Today))
        .child(item(Page::Projects))
        .child(item(Page::Reports))
        .footer(item(Page::Settings))
}

fn render_sidebar_row(s: &State, page: Page, k: &Kit, compact: bool) -> El {
    let (label, glyph, dark, light) = match page {
        Page::Dashboard => ("Dashboard", &icons::DASHBOARD, 0x82AEFF, 0x3264C8),
        Page::Today => ("Today", &icons::TODAY, 0x48D5A0, 0x087952),
        Page::Projects => ("Projects", &icons::PROJECTS, 0xF5BA62, 0xA45B08),
        Page::Reports => ("Reports", &icons::REPORTS, 0xF58DA5, 0xB53158),
        Page::Settings => ("Settings", &icons::SETTINGS, 0xB6A1F9, 0x7351B9),
    };
    let accent = Color::srgb(if k.dark { dark } else { light });
    let selected = s.navigation.page == page;
    let select = move |s: &mut State, tx: &mut Tx| {
        tx.instant();
        s.currency_menu = None;
        s.today.calendar = None;
        s.today.history = None;
        s.navigation.linked_task = None;
        s.navigation.page = page;
        s.refresh();
    };
    let side = k.text_size(36.);
    let symbol = icon(glyph, k.text_size(16.)).color(accent);
    let row = if compact {
        IconButton::from_el(symbol)
            .variant(IconButtonVariant::Ghost)
            .size_px(side, side)
            .label(label)
            .help(label)
            .on_press(select)
            .build(k)
            .key(format!("compact-{}", label.to_lowercase()))
    } else {
        SidebarRow::new(label)
            .selected(selected)
            .height(side)
            .title_style(TextStyle {
                weight: if selected { 600. } else { 500. },
                ..k.ty.ui
            })
            .avatar(symbol)
            .on_select(select)
            .build(k)
            .key(label.to_lowercase())
            .gap(10.)
    }
    .radius(8.);
    if selected {
        row.fill(accent.alpha(0.14))
    } else {
        row
    }
}
