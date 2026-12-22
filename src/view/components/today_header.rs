use crate::State;
use chrono::{Duration, Local, NaiveDate};
use rune::{Color, El, Icon, TextStyle, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit};

static PLAY: Icon = Icon {
    name: "timeline-play",
    view: 16.0,
    body: r#"<path d="M3 2 L14 8 L3 14 Z" fill="currentColor"/>"#,
};

static STOP: Icon = Icon {
    name: "timeline-stop",
    view: 16.0,
    body: r#"<rect x="2" y="2" width="12" height="12" rx="1.5" fill="currentColor"/>"#,
};

pub struct TodayHeader;

impl TodayHeader {
    pub fn render(date: NaiveDate, elapsed: Option<Duration>, k: &Kit) -> El {
        row()
            .w_full()
            .items_center()
            .gap(12.0)
            .child(Self::render_date(date, k))
            .children(elapsed.into_iter().map(|duration| {
                text(super::format_duration(duration))
                    .key("timer-elapsed")
                    .color(k.c.text_base)
            }))
            .child(Self::render_timer_button(elapsed.is_some(), k))
    }

    fn render_date(date: NaiveDate, k: &Kit) -> El {
        text(date.format("Today, %B %-d, %Y").to_string())
            .key("today-date")
            .font(TextStyle {
                size: 18.0,
                line_height: 24.0,
                ..k.ty.body_medium
            })
            .color(k.c.text_base)
            .grow(1.0)
            .min_w(0.0)
    }

    fn render_timer_button(running: bool, k: &Kit) -> El {
        let (glyph, label, background) = if running {
            (&STOP, "Stop", Color::srgb(0xD63642))
        } else {
            (&PLAY, "Play", Color::srgb(0x13834F))
        };

        IconButton::from_el(Self::render_timer_face(glyph))
            .variant(IconButtonVariant::Ghost)
            .label(label)
            .size_px(40.0, 40.0)
            .on_press(|s: &mut State, tx: &mut rune::Tx| {
                let now = Local::now();
                if let Err(error) = s.today.toggle_timer(s.storage.as_mut(), now) {
                    eprintln!("Timer toggle failed: {error:?}");
                    return;
                }
                if s.today.is_timer_running() {
                    tx.wake_at_unix_key(crate::TIMER_WAKE, (now.timestamp() + 1) * 1000);
                } else {
                    tx.cancel_wake(crate::TIMER_WAKE);
                }
                tx.instant();
            })
            .build(k)
            .fill(background)
            .radius(8.0)
            .border_gradient(1.0, Color::BLACK.alpha(0.18), Color::BLACK.alpha(0.52))
            .key("timeline-play")
    }

    fn render_timer_face(glyph: &'static Icon) -> El {
        row()
            .size(36.0, 36.0)
            .radius(6.0)
            .border_gradient(1.0, Color::WHITE.alpha(0.55), Color::WHITE.alpha(0.1))
            .center()
            .child(icon(glyph, 18.0).color(Color::WHITE))
    }
}
