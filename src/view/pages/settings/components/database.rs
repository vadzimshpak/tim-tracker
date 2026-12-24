use crate::state::State;
use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};

pub(crate) fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    if s.confirm_clear_database {
        Dialog::new("clear-database", "Clear database?")
            .open(true)
            .body_padded(true)
            .width(440.)
            .fit()
            .focus_return("clear-database-button")
            .on_close(cancel)
            .child(warning(s.today.is_timer_running(), k))
            .footer(actions(k))
            .build(k, overlays);
    }
    row().key("database-actions").w_full().child(
        Button::new("Clear database")
            .variant(ButtonVariant::Danger)
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.confirm_clear_database = true;
                tx.instant();
                tx.focus("clear-database-cancel", false);
            })
            .build(k)
            .key("clear-database-button"),
    )
}

fn warning(running: bool, k: &Kit) -> El {
    let line = |message: &'static str| {
        text(message)
            .w_full()
            .wrap()
            .font(k.ty.body)
            .color(k.c.text_base)
    };
    let warning = "This will permanently delete all workspaces, projects, tasks, archived tasks, time entries and saved exchange rates. All settings will be reset.";
    col()
        .w_full()
        .gap(10.)
        .child(line(warning).key("clear-data-warning"))
        .children(running.then(|| {
            line("The running timer will stop and its current entry will be deleted.")
                .key("clear-timer-warning")
        }))
        .child(line("Exported PDF files will stay on disk.").key("clear-pdf-note"))
        .child(
            line("This action cannot be undone.")
                .key("clear-irreversible")
                .font(k.ty.body_medium)
                .color(k.c.danger.fg),
        )
}

fn cancel(s: &mut State) {
    s.confirm_clear_database = false;
}

fn actions(k: &Kit) -> El {
    row()
        .w_full()
        .justify_end()
        .flex_wrap()
        .gap(8.)
        .child(
            Button::new("Cancel")
                .on_press(cancel)
                .build(k)
                .key("clear-database-cancel"),
        )
        .child(
            Button::new("Delete all data")
                .variant(ButtonVariant::Danger)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    if s.clear_database() {
                        crate::view::timer::cancel(tx);
                    }
                    tx.instant();
                })
                .build(k)
                .key("clear-database-confirm"),
        )
}
