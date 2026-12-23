use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use rune::{El, TextStyle, col, text};
use rune_kit::{Combobox, ComboboxOption, Kit};

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let settings = s.settings();
    let now = chrono::Utc::now();
    let running = s.today.is_timer_running();
    let status = match settings
        .previous_day
        .filter(|day| now < day.end && day.zone != settings.timezone)
    {
        Some(day) => format!(
            "Using {} until {}. Then {}.",
            day.zone,
            day.end.with_timezone(&day.zone).format("%b %d, %H:%M"),
            settings.timezone
        ),
        None => format!("Current time zone: {}", settings.timezone),
    };
    let hint = if running {
        "Stop the timer to change the time zone."
    } else {
        "If you tracked time today, changes start at midnight in the current zone. Past entries keep their original dates."
    };
    col()
        .w_full()
        .h_full()
        .padding(24.)
        .gap(18.)
        .child(
            text("Settings")
                .font(TextStyle::new(22., 600.))
                .color(k.c.text_base),
        )
        .child(
            col()
                .w_full()
                .tweak_standard_round()
                .padding(20.)
                .gap(12.)
                .child(
                    text("Time zone")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text(status)
                        .key("timezone-status")
                        .font(k.ty.body)
                        .color(k.c.text_muted)
                        .w_full()
                        .min_w(0.)
                        .wrap(),
                )
                .child(picker(s, k, overlays))
                .child(
                    text(hint)
                        .key("timezone-hint")
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .opacity(0.8)
                        .w_full()
                        .min_w(0.)
                        .wrap(),
                ),
        )
}

fn picker(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let options: Vec<_> = chrono_tz::TZ_VARIANTS
        .iter()
        .map(|zone| ComboboxOption::new(zone.name(), zone.name()))
        .collect();
    Combobox::new("timezone", &s.timezone_picker, &options, |s: &mut State| {
        &mut s.timezone_picker
    })
    .label("Time zone")
    .current(Some(s.settings().timezone.name()))
    .search_placeholder("Search by city or region")
    .disabled(s.today.is_timer_running())
    .fill()
    .on_choose(|s, id, tx| {
        if let Ok(zone) = id.parse() {
            s.change_timezone(zone);
        }
        tx.instant();
    })
    .build(k, overlays)
}
