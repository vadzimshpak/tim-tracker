use super::State;
use crate::core::exchange::ExchangeRates;
#[cfg(test)]
use crate::model::CurrencyDisplay;
use crate::services::exchange::{ExchangeRateProvider, Frankfurter};
use crate::view::navigation::Page;
use chrono::{DateTime, Duration, Utc};
use rune::{Tx, WakeKey};
use std::thread::JoinHandle;

const RATES_WAKE: WakeKey = WakeKey::new(4);
const INTERVAL: Duration = Duration::days(1);
const RETRY: Duration = Duration::hours(1);
const POLL: std::time::Duration = std::time::Duration::from_millis(250);

#[derive(Default)]
pub(crate) struct RateUpdate {
    worker: Option<JoinHandle<Result<ExchangeRates, String>>>,
    scheduled: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

impl RateUpdate {
    pub fn running(&self) -> bool {
        self.worker.is_some()
    }
}

impl State {
    pub(crate) fn request_rates(&mut self, tx: &mut Tx) {
        if self.exchange.running() || !self.settings().currency_display.unified {
            return;
        }
        self.exchange.error = None;
        match std::thread::Builder::new()
            .name("currency-rates".into())
            .spawn(|| Frankfurter.fetch())
        {
            Ok(worker) => {
                self.exchange.worker = Some(worker);
                tx.wake_after_key(RATES_WAKE, POLL);
            }
            Err(error) => self.finish_rates(Err(error.to_string()), tx),
        }
        tx.instant();
    }

    pub(crate) fn poll_rates(&mut self, tx: &mut Tx) -> bool {
        if let Some(worker) = self.exchange.worker.take() {
            if !worker.is_finished() {
                self.exchange.worker = Some(worker);
                tx.wake_after_key(RATES_WAKE, POLL);
                return false;
            }
            let result = worker
                .join()
                .unwrap_or_else(|_| Err("The rate service stopped unexpectedly.".into()));
            self.finish_rates(result, tx);
            return true;
        }
        if !self.settings().currency_display.unified {
            if self.exchange.scheduled.take().is_some() {
                tx.cancel_wake(RATES_WAKE);
            }
            return false;
        }
        let now = Utc::now();
        if let Some(due) = self.exchange.scheduled {
            if due > now && due - now <= INTERVAL {
                return false;
            }
        } else if let Some(rates) = self.rates() {
            let age = now - rates.fetched_at;
            if rates.oldest().is_some() && age >= Duration::zero() && age < INTERVAL {
                self.schedule_rates(rates.fetched_at + INTERVAL, tx);
                return false;
            }
        }
        self.request_rates(tx);
        true
    }

    fn schedule_rates(&mut self, due: DateTime<Utc>, tx: &mut Tx) {
        self.exchange.scheduled = Some(due);
        tx.wake_at_unix_key(RATES_WAKE, due.timestamp_millis());
    }

    fn finish_rates(&mut self, result: Result<ExchangeRates, String>, tx: &mut Tx) {
        let result = result.and_then(|rates| {
            self.storage
                .save_exchange_rates(rates)
                .map_err(|e| e.to_string())
        });
        let delay = if result.is_ok() { INTERVAL } else { RETRY };
        self.exchange.error = result.err();
        self.schedule_rates(Utc::now() + delay, tx);
        if matches!(self.navigation.page, Page::Dashboard | Page::Reports)
            && self.exchange.error.is_none()
        {
            self.refresh();
        }
        tx.instant();
    }
}

#[test]
fn failed_refresh_keeps_cached_rates_and_schedules_retry() {
    use crate::{core::exchange::sample_rates, model::Currency};
    use rune::{Env, Runtime, el};
    let mut state = State::default();
    state.set_currency_display(CurrencyDisplay::unified(Currency::Pln));
    let mut rt = Runtime::new(state, |_, _| el(), (600., 400.), Env::new(true, 1.));
    rt.update(|s, tx| {
        s.finish_rates(Ok(sample_rates()), tx);
        assert_eq!(s.dashboard.currency(), Currency::Pln);
        let last = s.rates().unwrap().fetched_at;
        let due = s.exchange.scheduled.unwrap();
        assert!(!s.poll_rates(tx));
        s.finish_rates(Err("Offline".into()), tx);
        assert_eq!(s.rates().unwrap().fetched_at, last);
        assert!(s.exchange.scheduled.unwrap() < due);
        assert!(!s.poll_rates(tx));
        assert_eq!(s.exchange.error.as_deref(), Some("Offline"));
        s.set_currency_display(CurrencyDisplay {
            unified: false,
            ..s.settings().currency_display
        });
        assert!(!s.poll_rates(tx));
        assert!(s.exchange.scheduled.is_none());
    });
}
