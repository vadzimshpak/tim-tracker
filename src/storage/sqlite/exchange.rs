use crate::core::{exchange::ExchangeRates, storage::StorageResult};
use crate::model::{Currency, CurrencyDisplay};
use rusqlite::{Connection, OptionalExtension};
use rust_decimal::Decimal;
use std::collections::BTreeMap;

fn get(db: &Connection, key: &str) -> StorageResult<Option<String>> {
    Ok(db
        .query_row("SELECT value FROM settings WHERE key=?", [key], |r| {
            r.get(0)
        })
        .optional()?)
}
fn put(db: &Connection, key: &str, value: &str) -> StorageResult<()> {
    db.execute("INSERT INTO settings(key,value) VALUES (?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[key,value])?;
    Ok(())
}
pub(super) fn load_display(db: &Connection) -> StorageResult<CurrencyDisplay> {
    Ok(get(db, "currency_display")?
        .as_deref()
        .and_then(Currency::from_code)
        .map_or(CurrencyDisplay::Separate, CurrencyDisplay::Unified))
}
pub(super) fn save_display(db: &Connection, display: CurrencyDisplay) -> StorageResult<()> {
    put(
        db,
        "currency_display",
        match display {
            CurrencyDisplay::Separate => "separate",
            CurrencyDisplay::Unified(currency) => currency.code(),
        },
    )
}

pub(super) fn load(db: &Connection) -> StorageResult<Option<ExchangeRates>> {
    let Some(at) = get(db, "fx_fetched_at")?.and_then(|v| v.parse().ok()) else {
        return Ok(None);
    };
    let mut quotes = BTreeMap::new();
    for currency in Currency::ALL {
        if let Some(rate) = get(db, &format!("fx_{}", currency.code()))?
            .and_then(|v| Decimal::from_str_exact(&v).ok())
        {
            quotes.insert(currency, rate);
        }
    }
    Ok(ExchangeRates::new(at, quotes))
}

pub(super) fn save(db: &mut Connection, rates: &ExchangeRates) -> StorageResult<()> {
    let tx = db.transaction()?;
    put(&tx, "fx_fetched_at", &rates.fetched_at.to_rfc3339())?;
    for currency in Currency::ALL {
        put(
            &tx,
            &format!("fx_{}", currency.code()),
            &rates.quote(currency).to_string(),
        )?;
    }
    tx.commit()?;
    Ok(())
}
