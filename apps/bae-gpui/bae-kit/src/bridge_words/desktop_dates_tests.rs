use std::time::SystemTime;

use bae_bridge::BridgeDay;
use bae_bridge_sync::BridgeSyncRetryOutcome;
use jiff::Timestamp;

use super::{strings, SyncRetryFailure};
use crate::strings::{DesktopTimeZone, HistoryWords};

fn timestamp(text: &str) -> Timestamp {
    text.parse().expect("ISO timestamp")
}

fn new_york() -> DesktopTimeZone {
    DesktopTimeZone::get("America/New_York").expect("New York zone")
}

#[test]
fn desktop_dates_history_keeps_the_recorded_day() {
    let strings = strings("en-US");
    let now = timestamp("2026-01-01T05:15:00Z").into();
    let play = timestamp("2026-01-01T02:00:00Z").as_millisecond();
    let recorded = BridgeDay { year: 2026, month: 1, day: 1 };
    assert_eq!(HistoryWords::day(&recorded, now, &new_york(), &strings).as_deref(), Some("Today"));
    let time = HistoryWords::time(play, &new_york(), &strings).expect("playing time");
    assert!(time.starts_with("9:00"), "{time}");
    let preceding = BridgeDay { year: 2025, month: 12, day: 31 };
    assert_eq!(
        HistoryWords::day(&preceding, now, &new_york(), &strings).as_deref(),
        Some("Yesterday")
    );
    let old = BridgeDay { year: 2025, month: 12, day: 30 };
    let heading = HistoryWords::day(&old, now, &new_york(), &strings).expect("calendar heading");
    assert!(heading.contains("Tuesday"), "{heading}");
}

#[test]
fn desktop_dates_use_the_offset_at_the_instant() {
    let strings = strings("de-DE");
    let zone = new_york();
    for (instant, expected) in [
        ("2026-03-08T06:59:00Z", "01:59"),
        ("2026-03-08T07:00:00Z", "03:00"),
        ("2026-11-01T05:30:00Z", "01:30"),
        ("2026-11-01T06:30:00Z", "01:30"),
    ] {
        assert_eq!(
            HistoryWords::time(timestamp(instant).as_millisecond(), &zone, &strings).as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn desktop_dates_format_clock_retry_and_calendar_date() {
    let de = strings("de-DE");
    let en = strings("en-US");
    let zone = new_york();
    let instant = timestamp("2026-03-08T19:09:00Z");
    assert_eq!(de.clock_time(instant.as_millisecond(), &zone).as_deref(), Some("15:09"));
    let english = en.clock_time(instant.as_millisecond(), &zone).expect("time");
    assert!(english.starts_with("3:09") && english.ends_with("PM"), "{english}");
    assert_eq!(
        de.clock_time(instant.as_millisecond(), &DesktopTimeZone::UTC).as_deref(),
        Some("19:09")
    );

    let until: SystemTime = instant.into();
    let cooldown = BridgeSyncRetryOutcome::CoolingDown { until };
    let error = cooldown.failure(&en, &zone).expect("cooldown");
    assert!(error.line.contains("Mar 8, 2026"), "{}", error.line);
    assert!(error.line.contains("3:09"), "{}", error.line);
    assert_eq!(en.calendar_date(until, &zone).as_deref(), Some("Mar 8, 2026"));
}
