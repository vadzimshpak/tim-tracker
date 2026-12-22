pub mod content;
pub mod sidebar;
pub mod spacer;
pub mod timeline;
pub mod timeline_entries;
pub mod today_header;
pub mod tweaks;

fn format_duration(duration: chrono::Duration) -> String {
    let seconds = duration.num_seconds();
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[test]
fn elapsed_hours_do_not_wrap_at_midnight() {
    assert_eq!(
        format_duration(chrono::Duration::seconds(90061)),
        "25:01:01"
    );
}
