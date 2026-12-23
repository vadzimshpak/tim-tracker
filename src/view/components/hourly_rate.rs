use crate::model::money::Money;
use rune::{Color, El, text};
use rune_kit::Kit;

pub fn color() -> Color {
    Color::srgb(0x36C987)
}

pub fn label(rate: Money) -> String {
    format!("{} {}/h", rate.currency().symbol(), rate.amount())
}

pub fn render(value: String, k: &Kit) -> El {
    text(value).font(k.ty.body_medium).color(color())
}

#[test]
fn formats_fractional_hourly_rates() {
    use crate::model::money::Currency;
    assert_eq!(
        label(Money::parse_rate("42.5", Currency::Eur).unwrap()),
        "€ 42.5/h"
    );
}
