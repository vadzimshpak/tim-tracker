use super::timeline_entries::TimelineEntries;
use crate::state::State;
use crate::view::components::time_display::TimeDisplay;
use crate::view::timer;
use crate::viewmodel::today::ClockReading;
use crate::viewmodel::today::TodayViewModel;
use chrono::NaiveDate;
use rune::{Color, El, Icon, Key, Mods, el, icon, row};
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

pub struct Header;

impl Header {
    pub fn render(date: NaiveDate, vm: &TodayViewModel, k: &Kit, overlays: &mut Vec<El>) -> El {
        let elapsed = vm.elapsed();
        row()
            .w_full()
            .items_center()
            .gap(12.0)
            .child(super::calendar::trigger(date, vm, k, overlays))
            .child(el().grow(1.).key("date-spacer"))
            .children(elapsed.into_iter().map(|duration| {
                TimeDisplay::duration_cell(duration, k.c.text_base).key("timer-elapsed")
            }))
            .child(Self::render_timer_button(
                elapsed.is_some(),
                vm.history.is_some() && elapsed.is_none(),
                k,
            ))
    }

    fn render_timer_button(running: bool, disabled: bool, k: &Kit) -> El {
        let (glyph, label, background) = if running {
            (&STOP, "Stop", Color::srgb(0xD63642))
        } else {
            (&PLAY, "Play", Color::srgb(0x13834F))
        };

        IconButton::from_el(Self::render_timer_face(glyph))
            .variant(IconButtonVariant::Ghost)
            .label(label)
            .disabled(disabled)
            .size_px(40.0, 40.0)
            .on_press(Self::toggle_timer)
            .build(k)
            .fill(background)
            .radius(8.0)
            .border_gradient(1.0, Color::BLACK.alpha(0.18), Color::BLACK.alpha(0.52))
            .key("timeline-play")
            .opacity(if disabled { 0.35 } else { 1. })
            .on_menu_shortcut(move |state, event, tx| {
                if disabled
                    || event.mods != Mods::NONE
                    || !matches!(&event.key, Key::Text(value) if value == " ")
                {
                    return false;
                }
                Self::toggle_timer(state, tx);
                true
            })
    }

    fn toggle_timer(s: &mut State, tx: &mut rune::Tx) {
        let now = ClockReading::now();
        if let Err(error) = s.toggle_timer(now) {
            eprintln!("Timer toggle failed: {error:?}");
            tx.instant();
            return;
        }
        if s.today.is_timer_running() {
            if matches!(s.today.entries, crate::viewmodel::LoadState::Ready(_)) {
                TimelineEntries::scroll_to_latest(tx);
            }
            timer::schedule_next_tick(tx, now.wall);
        } else {
            timer::cancel(tx);
        }
        tx.instant();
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
