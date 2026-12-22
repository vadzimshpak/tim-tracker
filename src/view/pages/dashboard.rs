use rune::{El, col, text};

pub fn render() -> El {
    col().w_full().h_full().center().child(text("Dashboard"))
}
