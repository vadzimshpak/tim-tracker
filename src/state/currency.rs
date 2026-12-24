use super::State;
use crate::core::exchange::ExchangeRates;
use crate::model::CurrencyDisplay;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CurrencyMenu {
    Mode,
    Base,
}

impl State {
    pub(crate) fn set_currency_display(&mut self, display: CurrencyDisplay) {
        self.currency_menu = None;
        if let Err(error) = self.storage.set_currency_display(display) {
            self.report_storage_error(&error);
        }
    }

    pub(crate) fn rates(&self) -> Option<&ExchangeRates> {
        self.storage.exchange_rates().map(AsRef::as_ref)
    }
}
