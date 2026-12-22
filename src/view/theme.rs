use rune::Color;

pub(super) fn period_color(running: bool) -> Color {
    Color::srgb(if running { 0x36C987 } else { 0x819AB4 })
}
