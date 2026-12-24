use crate::model::{Currency, Money};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Units of each currency per USD. A snapshot is either complete or rejected.
#[derive(Debug, PartialEq, Eq)]
pub struct ExchangeRates {
    pub fetched_at: DateTime<Utc>,
    quotes: BTreeMap<Currency, Decimal>,
    dates: BTreeMap<Currency, NaiveDate>,
}

impl ExchangeRates {
    pub fn new(fetched_at: DateTime<Utc>, mut quotes: BTreeMap<Currency, Decimal>) -> Option<Self> {
        quotes.insert(Currency::Usd, Decimal::ONE);
        // Reject corrupt quotes and keep conversion within Decimal's range.
        let bounds = Decimal::new(1, 1)..=Decimal::from(100_000);
        Currency::ALL
            .iter()
            .all(|c| quotes.get(c).is_some_and(|q| bounds.contains(q)))
            .then_some(Self {
                fetched_at,
                quotes,
                dates: BTreeMap::new(),
            })
    }

    pub fn with_dates(mut self, dates: BTreeMap<Currency, NaiveDate>) -> Option<Self> {
        if Currency::ALL
            .into_iter()
            .filter(|c| *c != Currency::Usd)
            .any(|currency| {
                dates
                    .get(&currency)
                    .is_none_or(|date| *date > self.fetched_at.date_naive())
            })
        {
            return None;
        }
        self.dates = dates;
        Some(self)
    }

    pub fn date(&self, currency: Currency) -> Option<NaiveDate> {
        self.dates.get(&currency).copied()
    }

    pub fn oldest(&self) -> Option<NaiveDate> {
        self.dates.values().copied().min()
    }

    pub fn date_label(&self) -> String {
        match (self.oldest(), self.dates.values().max()) {
            (Some(start), Some(end)) if start != *end => format!("{start} to {end}"),
            (Some(day), _) => day.to_string(),
            _ => "date unknown".into(),
        }
    }

    pub fn supersedes(&self, previous: &Self) -> bool {
        previous
            .dates
            .iter()
            .all(|(currency, date)| self.date(*currency) >= Some(*date))
    }

    pub fn quote(&self, currency: Currency) -> Decimal {
        self.quotes[&currency]
    }

    pub fn factor(&self, source: Currency, target: Currency) -> Decimal {
        self.quote(target) / self.quote(source)
    }
}

#[derive(Clone)]
pub struct Conversion {
    pub target: Currency,
    pub rates: Arc<ExchangeRates>,
}

impl Conversion {
    pub fn from_storage(storage: &dyn crate::core::storage::Storage) -> Option<Self> {
        let crate::model::CurrencyDisplay::Unified(target) = storage.settings().currency_display
        else {
            return None;
        };
        Some(Self {
            target,
            rates: storage.exchange_rates()?.clone(),
        })
    }

    pub fn note(storage: &dyn crate::core::storage::Storage) -> Option<String> {
        let crate::model::CurrencyDisplay::Unified(target) = storage.settings().currency_display
        else {
            return None;
        };
        Some(match storage.exchange_rates() {
            Some(rates) => format!(
                "Converted to {} using Frankfurter rates ({}), retrieved {} UTC",
                target.code(),
                rates.date_label(),
                rates.fetched_at.format("%Y-%m-%d %H:%M")
            ),
            None => "Exchange rates unavailable. Showing original currencies.".into(),
        })
    }

    pub fn convert(&self, value: Money) -> Money {
        value.convert(
            self.target,
            self.rates.quote(self.target),
            self.rates.quote(value.currency()),
        )
    }
}

#[cfg(test)]
pub(crate) fn sample_rates() -> ExchangeRates {
    let mut quotes = Currency::ALL
        .into_iter()
        .map(|c| (c, Decimal::ONE))
        .collect::<BTreeMap<_, _>>();
    quotes.insert(Currency::Eur, Decimal::new(8, 1));
    quotes.insert(Currency::Pln, Decimal::from(4));
    let now = Utc::now();
    let dates = Currency::ALL
        .into_iter()
        .filter(|c| *c != Currency::Usd)
        .map(|c| (c, now.date_naive()))
        .collect();
    ExchangeRates::new(now, quotes)
        .unwrap()
        .with_dates(dates)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converts_cross_rates_and_rounds_half_up() {
        let rates = Arc::new(sample_rates());
        let usd = Conversion {
            target: Currency::Usd,
            rates: rates.clone(),
        };
        assert_eq!(
            usd.convert(Money::from_cents(2, Currency::Pln)),
            Money::from_cents(1, Currency::Usd)
        );
        let eur = Conversion {
            target: Currency::Eur,
            rates,
        };
        assert_eq!(
            eur.convert(Money::from_cents(100, Currency::Pln)),
            Money::from_cents(20, Currency::Eur)
        );
        assert_eq!(
            eur.convert(Money::from_cents(123, Currency::Eur)),
            Money::from_cents(123, Currency::Eur)
        );
    }
    #[test]
    fn rejects_incomplete_and_invalid_quotes() {
        assert!(ExchangeRates::new(Utc::now(), BTreeMap::new()).is_none());
        let mut quotes = sample_rates().quotes;
        quotes.insert(Currency::Kzt, Decimal::ZERO);
        assert!(ExchangeRates::new(Utc::now(), quotes).is_none());
    }
}
