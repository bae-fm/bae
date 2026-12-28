use bae_gpui_bae_kit::BridgeDurationClock;
use bae_gpui_test_support::for_each_case;

use crate::test_strings::strings_in;

fn latin_clocks(locale: &str) {
    let strings = strings_in(locale);
    assert_eq!(strings.desktop_duration(BridgeDurationClock::of_length(187_000)), "3:07");
    assert_eq!(strings.desktop_duration(BridgeDurationClock::of_length(4_354_000)), "1:12:34");
    assert_eq!(strings.desktop_duration(BridgeDurationClock::of_length(360_000_000)), "100:00:00");
}

for_each_case!(latin_clocks: en => "en", fr => "fr", de => "de", ja => "ja");

#[test]
fn countdown_sign() {
    let clock = BridgeDurationClock { negative: true, hours: None, minutes: 0, seconds: 42 };
    assert_eq!(strings_in("de").desktop_duration(clock), "-0:42");
    // The left-to-right mark keeps the minus on the left of the digits.
    assert_eq!(strings_in("ar").desktop_duration(clock), "\u{200e}-0:42");
}

#[test]
fn locale_digits() {
    let clock = BridgeDurationClock::of_length(187_000);
    assert_eq!(strings_in("fa").desktop_duration(clock), "۳:۰۷");
}
