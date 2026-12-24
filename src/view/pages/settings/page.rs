use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use rune::{El, TextStyle, col, text};
use rune_kit::{Combobox, ComboboxOption, Kit};

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    col()
        .w_full()
        .h_full()
        .min_h(0.)
        .scroll(rune::ScrollSpec::default())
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
                        .key("timezone-label")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(picker(s, k, overlays))
                .child(
                    text(hint(s))
                        .key("timezone-hint")
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .opacity(0.8)
                        .w_full()
                        .min_w(0.)
                        .wrap(),
                ),
        )
        .child(super::components::currency_settings(s, k, overlays))
        .child(super::components::clear_database(s, k, overlays))
}

fn hint(s: &State) -> String {
    let settings = s.settings();
    let now = chrono::Utc::now();
    match settings
        .previous_day
        .filter(|day| now < day.end && day.zone != settings.timezone)
    {
        Some(day) => format!(
            "Using {} until {}. Then {}.",
            day.zone,
            day.end.with_timezone(&day.zone).format("%b %d, %H:%M"),
            settings.timezone
        ),
        None if s.today.is_timer_running() => "Stop the timer to change the time zone.".into(),
        None => "If you tracked time today, changes start at midnight in the current zone. Past entries keep their original dates.".into(),
    }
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
