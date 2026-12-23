use crate::core::storage::StorageError;
use crate::model::money::Currency;
use crate::model::workspace::ItemId;
use crate::state::{
    State,
    rate::{Menu, RateDraft},
};
use rune::{Color, El, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, Select, SelectAppearance, TextInput};

pub fn render(draft: &RateDraft, k: &Kit, layers: &mut Vec<El>) {
    let mut menus = Vec::new();
    let mut fields = col().w_full().gap(14.);
    if let Some(mode) = mode_field(draft, k, &mut menus) {
        fields = fields.child(mode);
    }
    let inherited = draft.parent.filter(|_| draft.inherited);
    let currency = inherited.map_or(draft.currency, |p| p.hourly_rate.currency());
    let rate = inherited.map(|p| TextEdit::new(p.hourly_rate.amount().to_string()));
    fields = fields
        .child(rate_field(draft, rate.as_ref().unwrap_or(&draft.rate), k))
        .child(currency_field(draft, currency, k, &mut menus));
    if let Some(error) = draft.error {
        fields = fields.child(text(error).key("rate-error").color(Color::srgb(0xF77979)));
    }
    Dialog::new("hourly-rate", "Hourly rate")
        .open(true)
        .body_padded(true)
        .width(380.)
        .fit()
        .on_close(close)
        .child(fields)
        .footer(actions(k))
        .build(k, layers);
    layers.extend(menus);
}

fn field(label: &'static str, input: El, k: &Kit) -> El {
    col()
        .w_full()
        .gap(6.)
        .child(text(label).font(k.ty.body_medium).color(k.c.text_base))
        .child(input)
}

fn rate_field(draft: &RateDraft, value: &TextEdit, k: &Kit) -> El {
    let input = TextInput::new(value)
        .label("Rate")
        .width(None)
        .disabled(draft.inherited)
        .on_edit_opt(|s: &mut State| {
            s.editors
                .rate
                .as_mut()
                .filter(|d| !d.inherited)
                .map(|d| &mut d.rate)
        })
        .build(k)
        .key("rate-input");
    field("Rate", input, k)
}

fn picker(menu: Menu, draft: &RateDraft, options: &[&str], current: &str) -> Select {
    let key = match menu {
        Menu::Mode => "rate-mode",
        Menu::Currency => "rate-currency",
    };
    Select::new(key, options)
        .appearance(SelectAppearance::Field)
        .fill()
        .current(Some(current))
        .open(draft.menu == Some(menu))
        .on_toggle(move |s: &mut State| {
            if let Some(d) = &mut s.editors.rate {
                d.menu = (d.menu != Some(menu)).then_some(menu);
            }
        })
        .on_close(move |s: &mut State| {
            if let Some(d) = &mut s.editors.rate
                && d.menu == Some(menu)
            {
                d.menu = None;
            }
        })
}

fn mode_field(draft: &RateDraft, k: &Kit, menus: &mut Vec<El>) -> Option<El> {
    let inherit = match draft.item {
        ItemId::Workspace(_) => return None,
        ItemId::Project(_) => "Inherit from workspace",
        ItemId::Task(_) => "Inherit from project",
    };
    let current = if draft.inherited { inherit } else { "Custom" };
    let select = picker(Menu::Mode, draft, &[inherit, "Custom"], current)
        .label("Rate source")
        .on_choose(move |s: &mut State, value, _| {
            if let Some(d) = &mut s.editors.rate {
                d.inherited = value == inherit;
                d.error = None;
                d.menu = None;
            }
        })
        .build(k, menus);
    Some(field("Rate source", select, k))
}

fn currency_field(draft: &RateDraft, currency: Currency, k: &Kit, menus: &mut Vec<El>) -> El {
    let select = picker(
        Menu::Currency,
        draft,
        &Currency::ALL.map(Currency::code),
        currency.code(),
    )
    .label("Currency")
    .disabled(draft.inherited)
    .on_choose(|s: &mut State, value, _| {
        if let Some(d) = &mut s.editors.rate
            && let Some(currency) = Currency::ALL.into_iter().find(|c| c.code() == value)
        {
            d.currency = currency;
            d.menu = None;
        }
    })
    .build(k, menus);
    field("Currency", select, k)
}

fn actions(k: &Kit) -> El {
    row()
        .w_full()
        .justify_end()
        .gap(8.)
        .child(
            Button::new("Cancel")
                .on_press(close)
                .build(k)
                .key("rate-cancel"),
        )
        .child(
            Button::new("Save")
                .variant(ButtonVariant::Submit)
                .on_press(save)
                .build(k)
                .key("rate-save"),
        )
}

fn close(s: &mut State) {
    s.editors.rate = None;
}

fn save(s: &mut State, tx: &mut Tx) {
    let Some(draft) = &mut s.editors.rate else {
        return;
    };
    match draft.save(s.storage.as_mut()) {
        Ok(()) => {
            close(s);
            s.refresh();
        }
        Err(StorageError::InvalidRate) => {
            draft.error = Some("Enter a nonnegative rate with up to 2 decimal places.")
        }
        Err(_) => draft.error = Some("Could not save this rate."),
    }
    tx.instant();
}
