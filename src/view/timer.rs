use crate::state::State;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use chrono::{DateTime, Local};
use rune::{Tx, WakeKey};

const TIMER_WAKE: WakeKey = WakeKey::new(1);

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let Some(last) = s.today.last_tick() else {
        return false;
    };
    let now = Local::now();
    schedule_next_tick(tx, now);
    if now.timestamp() == last.timestamp() {
        return false;
    }
    if let Err(error) = s.today.follow_clock(s.storage.as_mut(), now) {
        eprintln!("Timer update failed: {error:?}");
        s.notice = Some(Notice::new(
            "Timer update failed",
            "Check the system clock and try again.",
        ));
        return true;
    }
    tx.instant();
    s.page == Page::Today
}

pub(super) fn schedule_next_tick(tx: &mut Tx, now: DateTime<Local>) {
    tx.wake_at_unix_key(TIMER_WAKE, (now.timestamp() + 1) * 1000);
}

pub(super) fn cancel(tx: &mut Tx) {
    tx.cancel_wake(TIMER_WAKE);
}
