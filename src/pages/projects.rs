use rune::{col, El, text};

pub fn render() -> El {
    col()
        .w_full()
        .h_full()
        .center()
        .child(text("Projects"))
}
