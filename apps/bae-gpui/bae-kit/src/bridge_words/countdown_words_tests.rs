use std::{collections::HashSet, time::SystemTime};

use bae_bridge_shared::BridgeCountdown;

use super::{strings, CountdownWords};

/// A provider can ask bae to wait for hours.
const HOURS: u64 = 3 * 60 * 60;

fn countdown() -> BridgeCountdown {
    BridgeCountdown {
        key: "core.sync.cause.provider_wait.countdown".into(),
        until: SystemTime::UNIX_EPOCH,
    }
}

/// `line` as a tabular font measures it, in which each digit is as wide as another.
fn measured_as(line: &str) -> String {
    line.chars().map(|letter| if letter.is_numeric() { '0' } else { letter }).collect()
}

/// The lines measured for `language` are as wide as each line of the countdown.
fn measures_each_line(language: &str) {
    let (countdown, strings) = (countdown(), strings(language));
    let measured = countdown.lines_to_measure(HOURS, &strings);
    assert!(measured.len() <= 16, "{measured:?}");
    let measured: HashSet<String> = measured.iter().map(|line| measured_as(line)).collect();
    let counted_down: HashSet<String> = (0..=HOURS)
        .map(|second| measured_as(&countdown.line_with_seconds(second, &strings)))
        .collect();
    assert_eq!(measured, counted_down);
}

#[test]
fn a_countdown_of_hours_measures_a_handful_of_lines() {
    let lines = countdown().lines_to_measure(HOURS, &strings("en-US"));

    assert_eq!(
        lines,
        [
            "Resuming in 0 seconds.",
            "Resuming in 1 second.",
            "Resuming in 10 seconds.",
            "Resuming in 100 seconds.",
            "Resuming in 1,000 seconds.",
            "Resuming in 10,000 seconds.",
        ]
    );
}

#[test]
fn polish_measures_each_plural_form() {
    measures_each_line("pl");
}

#[test]
fn arabic_measures_each_plural_form() {
    measures_each_line("ar");
}
