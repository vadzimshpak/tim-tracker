use crate::model::{Currency, CurrencyDisplay};
use crate::state::{State, currency::CurrencyMenu};
use crate::view::components::tweaks::ElTweaks;
use rune::{El, col, row, text};
use rune_kit::{Button, Kit, Select, SelectAppearance};

const SEPARATE: &str = "Separate currencies";
const UNIFIED: &str = "Unified currency";

pub(crate) fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let display = s.settings().currency_display;
    let mode = match display {
        CurrencyDisplay::Separate => SEPARATE,
        CurrencyDisplay::Unified(_) => UNIFIED,
    };
    let description = "Applies to Dashboard, Reports and PDF exports. Today and Projects keep the original currencies.";
    let select = picker(s, CurrencyMenu::Mode, &[SEPARATE, UNIFIED], mode)
        .label("Currency display")
        .on_choose(|s: &mut State, value, tx| {
            let display = match (value, s.settings().currency_display) {
                (SEPARATE, _) => CurrencyDisplay::Separate,
                (_, CurrencyDisplay::Separate) => CurrencyDisplay::Unified(Currency::Usd),
                (_, mode) => mode,
            };
            s.set_currency_display(display);
            tx.instant();
        })
        .build(k, overlays);
    let card = col()
        .key("currency-settings")
        .w_full()
        .tweak_standard_round()
        .padding(20.)
        .gap(12.)
        .child(
            text("Currency display")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(select)
        .child(
            text(description)
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_full()
                .wrap(),
        );
    let CurrencyDisplay::Unified(base) = display else {
        return card;
    };
    card.child(
        text("Base currency")
            .key("base-label")
            .font(k.ty.body_medium)
            .color(k.c.text_base),
    )
    .child(
        picker(
            s,
            CurrencyMenu::Base,
            &Currency::ALL.map(Currency::code),
            base.code(),
        )
        .label("Base currency")
        .on_choose(|s: &mut State, value, tx| {
            if let Some(currency) = Currency::from_code(value) {
                s.set_currency_display(CurrencyDisplay::Unified(currency));
            }
            tx.instant();
        })
        .build(k, overlays),
    )
    .child(rates(s, base, k))
}

fn picker(s: &State, menu: CurrencyMenu, values: &[&str], current: &str) -> Select {
    let key = match menu {
        CurrencyMenu::Mode => "currency-mode",
        CurrencyMenu::Base => "currency-base",
    };
    Select::new(key, values)
        .appearance(SelectAppearance::Field)
        .fill()
        .current(Some(current))
        .open(s.currency_menu == Some(menu))
        .on_toggle(move |s: &mut State| {
            s.currency_menu = (s.currency_menu != Some(menu)).then_some(menu)
        })
        .on_close(move |s: &mut State| {
            if s.currency_menu == Some(menu) {
                s.currency_menu = None
            }
        })
}

fn rates(s: &State, base: Currency, k: &Kit) -> El {
    let busy = s.exchange.running();
    let refresh = Button::new(if busy { "Updating..." } else { "Refresh" })
        .disabled(busy)
        .on_press(State::request_rates)
        .build(k)
        .key("rates-refresh");
    let header = row()
        .key("rates-heading")
        .w_full()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(8.)
        .child(
            text("Frankfurter rates")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(refresh);
    let mut list = col()
        .key("exchange-rates")
        .w_full()
        .gap(8.)
        .child(header)
        .children(s.exchange.error.as_ref().map(|message| {
            text("Update failed. Retrying in an hour.")
                .key("rates-error")
                .help(message.clone())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_full()
                .wrap()
        }));
    let Some(rates) = s.rates() else {
        return list.child(
            text("No rates available. Showing original currencies.")
                .key("rates-missing")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_full()
                .wrap(),
        );
    };
    list = list.child(
        text(format!(
            "Rates ({}) - retrieved {}",
            rates.date_label(),
            rates
                .fetched_at
                .with_timezone(&s.settings().timezone)
                .format("%b %-d, %Y %H:%M %Z")
        ))
        .key("rates-updated")
        .w_full()
        .wrap()
        .font(k.ty.small)
        .color(k.c.text_muted),
    );
    list.children(
        Currency::ALL
            .into_iter()
            .filter(|c| *c != base)
            .map(|currency| {
                row()
                    .key(format!("fx-{}", currency.code()))
                    .help(
                        [currency, base]
                            .into_iter()
                            .filter_map(|c| {
                                rates.date(c).map(|date| format!("{} {date}", c.code()))
                            })
                            .collect::<Vec<_>>()
                            .join(" / "),
                    )
                    .w_full()
                    .justify_between()
                    .child(
                        text(format!("1 {}", currency.code()))
                            .font(k.ty.body)
                            .color(k.c.text_base),
                    )
                    .child(
                        text(format!(
                            "{:.6} {}",
                            rates.factor(currency, base),
                            base.code()
                        ))
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                    )
            }),
    )
}
