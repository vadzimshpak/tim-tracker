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
    let saved = get(db, "currency_display")?;
    // Older databases stored the active currency code in the mode field.
    let legacy = saved.as_deref().and_then(Currency::from_code);
    let base = get(db, "base_currency")?
        .as_deref()
        .and_then(Currency::from_code)
        .or(legacy)
        .unwrap_or(Currency::Usd);
    Ok(CurrencyDisplay {
        unified: legacy.is_some() || saved.as_deref() == Some("unified"),
        base,
    })
}

pub(super) fn save_display(db: &mut Connection, display: CurrencyDisplay) -> StorageResult<()> {
    let tx = db.transaction()?;
    put(
        &tx,
        "currency_display",
        if display.unified {
            "unified"
        } else {
            "separate"
        },
    )?;
    put(&tx, "base_currency", display.base.code())?;
    tx.commit()?;
    Ok(())
}

pub(super) fn load(db: &Connection) -> StorageResult<Option<ExchangeRates>> {
    let Some(at) = get(db, "fx_fetched_at")?.and_then(|v| v.parse().ok()) else {
        return Ok(None);
    };
    let mut quotes = BTreeMap::new();
    let mut dates = BTreeMap::new();
    for currency in Currency::ALL {
        if let Some(rate) = get(db, &format!("fx_{}", currency.code()))?
            .and_then(|v| Decimal::from_str_exact(&v).ok())
        {
            quotes.insert(currency, rate);
            if let Some(date) =
                get(db, &format!("fx_date_{}", currency.code()))?.and_then(|v| v.parse().ok())
            {
                dates.insert(currency, date);
            }
        }
    }
    let cached = ExchangeRates::new(at, quotes);
    if dates.is_empty() {
        return Ok(cached);
    }
    Ok(cached.and_then(|rates| rates.with_dates(dates)))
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
        if let Some(date) = rates.date(currency) {
            put(
                &tx,
                &format!("fx_date_{}", currency.code()),
                &date.to_string(),
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}
