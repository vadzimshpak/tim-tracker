use super::*;
use crate::{
    core::storage::{Storage, WorkTimeFilter},
    model::{Currency, ItemId, ParamOverride, WorkspaceParams},
    storage::memory::MemoryStorage,
};
use chrono::{Duration, Local, TimeZone, Utc};

#[test]
fn report_groups_periods_by_historical_rate_and_sums_rounded_amounts() {
    let mut store = MemoryStorage::default();
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 10, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, now).unwrap();
    let w = store.create_workspace("Work").unwrap();
    let p = store.create_project(w, "Project").unwrap();
    let task = store.create_task(p, "Task").unwrap();
    let start = now.with_timezone(&Local);
    for i in [0, 2] {
        let at = start + Duration::seconds(i);
        let id = store.start_work_time(Some(task), at).unwrap();
        store
            .finish_work_time(id, at + Duration::seconds(1))
            .unwrap();
    }
    store
        .set_params(
            ItemId::Task(task),
            ParamOverride::Custom(WorkspaceParams::parse_rate("36", Currency::Eur).unwrap()),
        )
        .unwrap();
    let id = store
        .start_work_time(Some(task), start + Duration::seconds(5))
        .unwrap();
    store
        .finish_work_time(id, start + Duration::seconds(105))
        .unwrap();
    store
        .complete_task(task, start + Duration::seconds(106))
        .unwrap();
    let report = build(
        &store,
        WorkTimeFilter::day(now.date_naive()),
        "All projects".into(),
        now + Duration::minutes(2),
    )
    .unwrap();
    assert_eq!(report.completed, 1);
    assert_eq!(report.rows.len(), 2);
    assert_eq!(report.summary.duration, Duration::seconds(102));
    assert_eq!(format::earnings(&report.summary), "USD 0.02   EUR 1.00");
    assert_eq!(report.daily[0].earnings(), report.summary.earnings());
    store
        .save_exchange_rates(crate::core::exchange::sample_rates())
        .unwrap();
    store
        .set_currency_display(crate::model::CurrencyDisplay::unified(Currency::Pln))
        .unwrap();
    let unified = build(
        &store,
        WorkTimeFilter::day(now.date_naive()),
        "All projects".into(),
        now + Duration::minutes(2),
    )
    .unwrap();
    assert_eq!(format::earnings(&unified.summary), "PLN 5.08");
    assert_eq!(format::earnings(&unified.daily[0]), "PLN 5.08");
    assert_eq!(format::charts(&unified).count(), 1);
    assert_eq!(format::rate(unified.rows[1].rate), "PLN 180.00/h");
    assert_eq!(format::earnings(&unified.rows[0].summary), "PLN 0.08");
    assert_eq!(format::earnings(&unified.rows[1].summary), "PLN 5.00");
    assert!(unified.rate_note.is_some());
    assert!(export(&unified).unwrap().starts_with(b"%PDF-"));
    assert_eq!(format::earnings(&report.summary), "USD 0.02   EUR 1.00");
}

#[test]
fn export_real_pdf_with_multiple_pages_and_literal_task_names() {
    let mut store = MemoryStorage::default();
    let now = Utc.with_ymd_and_hms(2026, 1, 1, 10, 0, 0).unwrap();
    store.change_timezone(chrono_tz::UTC, now).unwrap();
    let w = store.create_workspace("Студия").unwrap();
    let p = store.create_project(w, "Design & Development").unwrap();
    for i in 0..55 {
        let task = store
            .create_task(p, &format!("Задача {i} #panic() $ [test]"))
            .unwrap();
        let at = (now + Duration::days(i % 30) + Duration::minutes(i)).with_timezone(&Local);
        let id = store.start_work_time(Some(task), at).unwrap();
        store
            .finish_work_time(id, at + Duration::seconds(30))
            .unwrap();
    }
    let report = build(
        &store,
        WorkTimeFilter {
            to: now.date_naive() + Duration::days(30),
            ..WorkTimeFilter::day(now.date_naive())
        },
        "All projects".into(),
        now + Duration::days(31),
    )
    .unwrap();
    let pdf = export(&report).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.len() > 10000);
}
