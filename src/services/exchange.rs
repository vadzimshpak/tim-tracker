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
        parse(&body).ok_or_else(|| INVALID.to_owned())
    }
}

fn parse(body: &str) -> Option<ExchangeRates> {
    let data: serde_json::Value = serde_json::from_str(body).ok()?;
    let mut quotes = BTreeMap::new();
    for row in data.as_array()? {
        if row.get("base")?.as_str()? != "USD" {
            return None;
        }
        let currency = Currency::from_code(row.get("quote")?.as_str()?)?;
        let quote = Decimal::from_str_exact(&row.get("rate")?.as_number()?.to_string()).ok()?;
        if currency == Currency::Usd || quotes.insert(currency, quote).is_some() {
            return None;
        }
    }
    ExchangeRates::new(Utc::now(), quotes)
}

#[cfg(test)]
mod tests {
    use super::*;
    const RESPONSE: &str = r#"[{"base":"USD","quote":"EUR","rate":0.93572},
    {"base":"USD","quote":"GBP","rate":0.78267},
    {"base":"USD","quote":"KZT","rate":461.82},
    {"base":"USD","quote":"PLN","rate":4.1505},
    {"base":"USD","quote":"RUB","rate":82.58},
    {"base":"USD","quote":"UAH","rate":45.026}]"#;

    #[test]
    fn parses_exact_quotes_and_rejects_bad_snapshots() {
        let rates = parse(RESPONSE).unwrap();
        assert_eq!(rates.quote(Currency::Eur), Decimal::new(93572, 5));
        for body in [
            "[]".into(),
            RESPONSE.replace("UAH", "EUR"),
            RESPONSE.replace("USD", "PLN"),
            RESPONSE.replace("0.93572", "0"),
        ] {
            assert!(parse(&body).is_none());
        }
    }

    #[test]
    #[ignore = "requires live Frankfurter HTTPS access"]
    fn frankfurter_live() {
        let rates = Frankfurter.fetch().unwrap();
        assert_eq!(rates.quote(Currency::Usd), Decimal::ONE);
    }
}
