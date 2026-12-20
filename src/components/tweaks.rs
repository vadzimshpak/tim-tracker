use rune::{oklch, El, Color};

pub trait ElTweaks {
    fn tweak_standard_round(self) -> Self;
}

impl ElTweaks for El {
    fn tweak_standard_round(self) -> Self {
        self
            .fill(oklch(0.25, 0.0, 0.0))
            .border(1.0, Color::srgb(0x292A2C))
            .radius(8.)
            .clip_soft(0.)
    }
}