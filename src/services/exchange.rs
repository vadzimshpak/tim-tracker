use crate::core::exchange::ExchangeRates;
use crate::model::Currency;
use chrono::Utc;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const URL: &str = "https://api.frankfurter.dev/v2/rates?base=USD&quotes=EUR,GBP,RUB,UAH,KZT,PLN";
const INVALID: &str = "The exchange rate service returned invalid or incomplete rates.";

pub trait ExchangeRateProvider {
    fn fetch(&self) -> Result<ExchangeRates, String>;
}

pub struct Frankfurter;

impl ExchangeRateProvider for Frankfurter {
    fn fetch(&self) -> Result<ExchangeRates, String> {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(true)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(12)))
            .build()
            .new_agent();
        let mut response = agent.get(URL).call().map_err(|error| error.to_string())?;
        let body = response
            .body_mut()
            .with_config()
            .limit(32 * 1024)
            .read_to_string()
            .map_err(|error| error.to_string())?;
        parse(&body, Utc::now()).ok_or_else(|| INVALID.to_owned())
    }
}

fn parse(body: &str, now: chrono::DateTime<Utc>) -> Option<ExchangeRates> {
    let data: serde_json::Value = serde_json::from_str(body).ok()?;
    let mut quotes = BTreeMap::new();
    let mut dates = BTreeMap::new();
    for row in data.as_array()? {
        if row.get("base")?.as_str()? != "USD" {
            return None;
        }
        let currency = Currency::from_code(row.get("quote")?.as_str()?)?;
        let date = row
            .get("date")?
            .as_str()?
            .parse::<chrono::NaiveDate>()
            .ok()?;
        // Accommodate weekends and bank holidays without accepting an old feed.
        if !(0..=7).contains(&(now.date_naive() - date).num_days()) {
            return None;
        }
        dates.insert(currency, date);
        let quote = Decimal::from_str_exact(&row.get("rate")?.as_number()?.to_string()).ok()?;
        if currency == Currency::Usd || quotes.insert(currency, quote).is_some() {
            return None;
        }
    }
    ExchangeRates::new(now, quotes)?.with_dates(dates)
}

#[cfg(test)]
mod tests {
    use super::*;
    const RESPONSE: &str = r#"[{"date":"2026-01-05","base":"USD","quote":"EUR","rate":0.93572},
    {"date":"2026-01-05","base":"USD","quote":"GBP","rate":0.78267},
    {"date":"2026-01-05","base":"USD","quote":"KZT","rate":461.82},
    {"date":"2026-01-05","base":"USD","quote":"PLN","rate":4.1505},
    {"date":"2026-01-05","base":"USD","quote":"RUB","rate":82.58},
    {"date":"2026-01-05","base":"USD","quote":"UAH","rate":45.026}]"#;

    #[test]
    fn parses_exact_quotes_and_rejects_bad_snapshots() {
        let now = "2026-01-06T12:00:00Z".parse().unwrap();
        let rates = parse(RESPONSE, now).unwrap();
        let mixed = RESPONSE.replacen("2026-01-05", "2026-01-02", 1);
        let older = parse(&mixed, now).unwrap();
        assert_eq!(older.date_label(), "2026-01-02 to 2026-01-05");
        assert!(!older.supersedes(&rates));
        assert!(rates.supersedes(&older));
        assert_eq!(rates.quote(Currency::Eur), Decimal::new(93572, 5));
        for body in [
            "[]".into(),
            RESPONSE.replace("date", "missing"),
            RESPONSE.replace("2026-01-05", "2026-01-07"),
            RESPONSE.replace("2026-01-05", "2025-12-01"),
            RESPONSE.replace("UAH", "EUR"),
            RESPONSE.replace("USD", "PLN"),
            RESPONSE.replace("0.93572", "0"),
        ] {
            assert!(parse(&body, now).is_none());
        }
    }

    #[test]
    #[ignore = "requires live Frankfurter HTTPS access"]
    fn frankfurter_live() {
        let rates = Frankfurter.fetch().unwrap();
        assert_eq!(rates.quote(Currency::Usd), Decimal::ONE);
    }
}
