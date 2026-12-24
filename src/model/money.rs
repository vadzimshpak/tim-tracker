use chrono::Duration;
use rust_decimal::{Decimal, RoundingStrategy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Currency {
    Usd,
    Eur,
    Gbp,
    Rub,
    Uah,
    Kzt,
    Pln,
}

impl Currency {
    pub const ALL: [Self; 7] = [
        Self::Usd,
        Self::Eur,
        Self::Gbp,
        Self::Rub,
        Self::Uah,
        Self::Kzt,
        Self::Pln,
    ];

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.code() == code)
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Rub => "RUB",
            Self::Uah => "UAH",
            Self::Kzt => "KZT",
            Self::Pln => "PLN",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Usd => "$",
            Self::Eur => "\u{20ac}",
            Self::Gbp => "\u{a3}",
            Self::Rub => "\u{20bd}",
            Self::Uah => "\u{20b4}",
            Self::Kzt => "\u{20b8}",
            Self::Pln => "z\u{142}",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: Decimal,
    currency: Currency,
}

impl Money {
    pub const ZERO_USD: Self = Self {
        amount: Decimal::ZERO,
        currency: Currency::Usd,
    };

    pub fn from_cents(cents: u64, currency: Currency) -> Self {
        Self {
            amount: Decimal::from_i128_with_scale(i128::from(cents), 2).normalize(),
            currency,
        }
    }

    pub fn parse_rate(input: &str, currency: Currency) -> Option<Self> {
        let input = input.trim().replace(',', ".");
        if !input.bytes().all(|c| c.is_ascii_digit() || c == b'.')
            || input
                .split_once('.')
                .is_some_and(|(_, digits)| digits.len() > 2)
        {
            return None;
        }
        let amount = Decimal::from_str_exact(&input).ok()?.normalize();
        // Keep rates representable as whole minor units without overflowing daily calculations.
        (amount <= Decimal::from_i128_with_scale(i128::from(u64::MAX), 2))
            .then_some(Self { amount, currency })
    }

    pub fn amount(self) -> Decimal {
        self.amount
    }

    pub fn currency(self) -> Currency {
        self.currency
    }

    pub fn earnings(self, elapsed: Duration) -> Self {
        let seconds = Decimal::from(elapsed.num_seconds())
            + Decimal::new(i64::from(elapsed.subsec_nanos()), 9);
        let amount = (self.amount * seconds / Decimal::from(3600))
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
        Self {
            amount,
            currency: self.currency,
        }
    }

    pub(crate) fn convert(
        self,
        target: Currency,
        numerator: Decimal,
        denominator: Decimal,
    ) -> Self {
        if self.currency == target {
            return self;
        }
        let amount = (self.amount * numerator / denominator)
            .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
        Self {
            amount,
            currency: target,
        }
    }

    pub(crate) fn accumulate(self, totals: &mut Vec<Self>) {
        match totals.binary_search_by_key(&self.currency, |m| m.currency) {
            Ok(index) => totals[index].amount += self.amount,
            Err(index) => totals.insert(index, self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hourly_input_accepts_only_nonnegative_rates_with_at_most_two_decimals() {
        for input in [
            "",
            ".",
            "-1",
            "NaN",
            "inf",
            "1e2",
            "1_00",
            "12,345",
            "1.000",
            "1,2.3",
            "184467440737095516.16",
        ] {
            assert_eq!(Money::parse_rate(input, Currency::Eur), None, "{input}");
        }
        for input in ["42.50", " 42,50 ", "42.5"] {
            assert_eq!(
                Money::parse_rate(input, Currency::Eur),
                Some(Money::from_cents(4250, Currency::Eur))
            );
        }
        assert_eq!(
            Money::parse_rate("0", Currency::Eur),
            Some(Money::from_cents(0, Currency::Eur))
        );
    }

    #[test]
    fn earnings_round_half_a_cent_up_and_keep_subsecond_precision() {
        let rate = Money::from_cents(1800, Currency::Usd);
        for (millis, cents) in [(2999, 1), (3000, 2), (3001, 2)] {
            assert_eq!(
                rate.earnings(Duration::milliseconds(millis)),
                Money::from_cents(cents, Currency::Usd)
            );
        }
        let rate = Money::from_cents(2000, Currency::Usd);
        assert_eq!(
            rate.earnings(Duration::seconds(32)),
            Money::from_cents(18, Currency::Usd)
        );
    }
}
