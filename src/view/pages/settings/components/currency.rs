use crate::model::{Currency, CurrencyDisplay};
use crate::state::{State, currency::CurrencyMenu};
use crate::view::components::tweaks::ElTweaks;
use rune::{El, col, row, text};
use rune_kit::{Kit, Select, SelectAppearance};

const SEPARATE: &str = "Separate currencies";
const UNIFIED: &str = "Unified currency";

pub(crate) fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let display = s.settings().currency_display;
    let mode = match display {
        CurrencyDisplay::Separate => SEPARATE,
        CurrencyDisplay::Unified(_) => UNIFIED,
    };
    let card=col().key("currency-settings").w_full().tweak_standard_round().padding(20.).gap(12.)
        .child(text("Currency display").font(k.ty.body_medium).color(k.c.text_base))
        .child(picker(s,CurrencyMenu::Mode,&[SEPARATE,UNIFIED],mode)
            .label("Currency display")
            .on_choose(|s:&mut State,value,tx|{
                let mode=if value==SEPARATE{CurrencyDisplay::Separate}
                    else if matches!(s.settings().currency_display,CurrencyDisplay::Separate){CurrencyDisplay::Unified(Currency::Usd)}
                    else{s.settings().currency_display};
                s.set_currency_display(mode);
                tx.instant();
            }).build(k,overlays))
        .child(text("Applies to Dashboard, Reports and PDF exports. Today and Projects keep the original currencies.").font(k.ty.small).color(k.c.text_muted).w_full().wrap());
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
    let mut list = col().key("exchange-rates").w_full().gap(8.);
    let Some(rates) = s.rates() else {
        return list.child(
            text("No rates available. Showing original currencies.")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_full()
                .wrap(),
        );
    };
    list = list.child(
        text(format!(
            "Last updated {}",
            rates
                .fetched_at
                .with_timezone(&s.settings().timezone)
                .format("%b %-d, %Y %H:%M %Z")
        ))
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
