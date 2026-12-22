pub mod content;
pub mod sidebar;
pub mod spacer;
pub mod timeline;
pub mod timeline_entries;
pub mod today_header;
pub mod tweaks;

use rune::{Color, El, el, text};

fn period_color(running: bool) -> Color {
    Color::srgb(if running { 0x36C987 } else { 0x819AB4 })
}

fn time_text(value: String, color: Color) -> El {
    text(value).font_features([(*b"tnum", 1)]).color(color)
}

fn duration_cell(duration: chrono::Duration, color: Color) -> El {
    el().w(84.0)
        .center()
        .child(time_text(format_duration(duration), color))
}

fn format_duration(duration: chrono::Duration) -> String {
    let seconds = duration.num_seconds();
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[test]
fn elapsed_hours_do_not_wrap_at_midnight() {
    assert_eq!(
        format_duration(chrono::Duration::seconds(90061)),
        "25:01:01"
    );
}

#[test]
fn ticking_digits_keep_the_same_bounds() {
    use rune::{Env, Runtime};

    let mut rt = Runtime::new(
        11_i64,
        |seconds, _| {
            let value = format_duration(chrono::Duration::seconds(*seconds));
            el().center()
                .child(time_text(value, Color::WHITE).key("digits"))
        },
        (240., 60.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    let before = rt.presented("digits").unwrap().0;
    assert!(before[2] > 0.);
    rt.update(|seconds, tx| {
        *seconds = 58;
        tx.instant();
    });
    rt.frame(1.);
    assert_eq!(rt.presented("digits").unwrap().0, before);
}
