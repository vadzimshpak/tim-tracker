use chrono::Duration;
use rune::{Color, El, el, text};

pub struct TimeDisplay;

impl TimeDisplay {
    pub fn render(value: String, color: Color) -> El {
        text(value).font_features([(*b"tnum", 1)]).color(color)
    }

    pub fn duration(duration: Duration, color: Color) -> El {
        Self::render(format_duration(duration), color)
    }

    pub fn duration_cell(duration: Duration, color: Color) -> El {
        el().w(84.0).center().child(Self::duration(duration, color))
    }
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.num_seconds();
    if seconds == 0 && duration > Duration::zero() {
        return "<1s".into();
    }
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[test]
fn subsecond_fragments_are_distinct_from_zero() {
    assert_eq!(format_duration(Duration::milliseconds(800)), "<1s");
    assert_eq!(format_duration(Duration::zero()), "00:00:00");
}

#[test]
fn elapsed_hours_do_not_wrap_at_midnight() {
    assert_eq!(format_duration(Duration::seconds(90061)), "25:01:01");
}

#[test]
fn ticking_digits_keep_the_same_bounds() {
    use rune::{Env, Runtime};

    let mut rt = Runtime::new(
        11_i64,
        |seconds, _| {
            let value = format_duration(Duration::seconds(*seconds));
            el().center()
                .child(TimeDisplay::render(value, Color::WHITE).key("digits"))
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
