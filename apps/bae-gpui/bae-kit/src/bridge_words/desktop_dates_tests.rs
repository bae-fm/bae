use std::time::{Duration, SystemTime};

use bae_bridge::BridgeDay;
use bae_bridge_shared::{BridgeSyncShown, BridgeSyncStatusWord, BridgeSyncTone};
use bae_bridge_sync::BridgeSyncRetryOutcome;
use jiff::Timestamp;

use super::{strings, LastSyncedWords, SyncRetryFailure};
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
    assert_eq!(
        HistoryWords::day(&recorded, now, Some(&new_york()), &strings).as_deref(),
        Some("Today")
    );
    let time = HistoryWords::time(play, &new_york(), &strings).expect("playing time");
    assert!(time.starts_with("9:00"), "{time}");
    let preceding = BridgeDay { year: 2025, month: 12, day: 31 };
    assert_eq!(
        HistoryWords::day(&preceding, now, Some(&new_york()), &strings).as_deref(),
        Some("Yesterday")
    );
    let old = BridgeDay { year: 2025, month: 12, day: 30 };
    let heading =
        HistoryWords::day(&old, now, Some(&new_york()), &strings).expect("calendar heading");
    assert!(heading.contains("Tuesday"), "{heading}");
    let unzoned = HistoryWords::day(&recorded, now, None, &strings).expect("calendar heading");
    assert!(unzoned.contains("Thursday"), "{unzoned}");
}

#[test]
fn desktop_dates_next_day_starts_at_local_midnight() {
    let now = timestamp("2026-01-01T05:15:00Z").as_millisecond();
    let next = timestamp("2026-01-02T05:00:00Z").as_millisecond();
    assert_eq!(HistoryWords::next_day_start(now, &new_york()), Some(next));
}

mod desktop_dates_use_the_offset_at_the_instant {
    use super::*;

    macro_rules! cases {
        ($($name:ident: $instant:literal => $expected:literal),+ $(,)?) => {
            $(
                #[test]
                fn $name() {
                    let millis = timestamp($instant).as_millisecond();
                    let text = HistoryWords::time(millis, &new_york(), &strings("de-DE"));
                    assert_eq!(text.as_deref(), Some($expected));
                }
            )+
        };
    }

    cases! {
        before_spring_change: "2026-03-08T06:59:00Z" => "01:59",
        after_spring_change: "2026-03-08T07:00:00Z" => "03:00",
        before_autumn_change: "2026-11-01T05:30:00Z" => "01:30",
        after_autumn_change: "2026-11-01T06:30:00Z" => "01:30",
    }
}

#[test]
fn desktop_dates_format_clock_and_retry() {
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
}

#[test]
fn desktop_dates_subsecond_sync_reads_as_elapsed() {
    let now: SystemTime = timestamp("2026-03-08T19:09:00Z").into();
    let shown = BridgeSyncShown {
        status: BridgeSyncStatusWord::Offline,
        status_key: "core.sync.offline".into(),
        short_status_key: "core.sync.offline".into(),
        tone: BridgeSyncTone::Warning,
        cause: None,
        fix: None,
        last_synced: Some(now - Duration::from_millis(250)),
    };
    assert_eq!(shown.last_synced_line(now, &strings("en-US")).as_deref(), Some("0 seconds ago"));
}
