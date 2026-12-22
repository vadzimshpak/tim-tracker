use super::navigation::navigate;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Color, El, Icon, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

pub(super) fn render(
    title: &str,
    target: ProjectLevel,
    glyph: &'static Icon,
    accent: Color,
    k: &Kit,
) -> El {
    let badge = el()
        .size(32., 32.)
        .radius(8.)
        .center()
        .fill(accent.alpha(0.14))
        .child(icon(glyph, 18.).color(accent));
    let top = row()
        .w_full()
        .items_center()
        .child(badge)
        .child(el().grow(1.))
        .child(icon(&glyphs::CHEVRON_RIGHT, 16.).color(k.c.text_muted));
    let face = col()
        .min_w(0.)
        .h(108.)
        .padding(16.)
        .gap(16.)
        .radius(10.)
        .fill(k.c.surface_raised)
        .hover(k.c.surface_raised_hover)
        .border_gradient(1., k.c.border_base, k.c.border_muted)
        .child(top)
        .child(
            text(title.to_owned())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .truncate_fade(),
        );
    navigate(face, target)
}
