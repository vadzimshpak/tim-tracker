use rune::{El, el};

pub struct Spacer;

impl Spacer {
    pub fn render(height: f32) -> El {
        el().h(height).shrink_by(0.0)
    }
}
