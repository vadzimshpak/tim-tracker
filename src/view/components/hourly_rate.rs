use crate::model::workspace::WorkspaceParams;
use rune::{Color, El, text};
use rune_kit::Kit;

pub fn color() -> Color {
    Color::srgb(0x36C987)
}

pub fn label(params: &WorkspaceParams) -> String {
    format!("{} {}/h", params.currency().symbol(), params.rate())
}

pub fn render(value: String, k: &Kit) -> El {
    text(value).font(k.ty.body_medium).color(color())
}

#[test]
fn formats_fractional_hourly_rates() {
    use crate::model::workspace::Currency;
    assert_eq!(
        label(&WorkspaceParams::new(42.5, Currency::Eur).unwrap()),
        "€ 42.5/h"
    );
}
