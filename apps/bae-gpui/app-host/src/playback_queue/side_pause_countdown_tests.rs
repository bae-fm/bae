use std::time::{Duration, SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{
        side_pause_countdown_enabled, BridgeText, CountdownWords, SidePauseWords,
        SIDE_PAUSE_CHOICES,
    },
    strings::{shipped_locales, LocalePreferences, MessageBugs, Strings},
    text, BridgeCountdown, BridgeSideHeading, BridgeSidePausePrompt,
};

fn strings() -> Strings {
    strings_for("en-US")
}

fn strings_for(locale: &str) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![locale.into()], ..Default::default() }.resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    )
}

#[test]
fn picker_follows_the_pause_setting() {
    let mut config = bae_gpui_fake_core::fake_config("library");
    config.pause_between_sides = true;
    assert!(side_pause_countdown_enabled(&config));
    config.pause_between_sides = false;
    assert!(!side_pause_countdown_enabled(&config));
}

#[test]
fn countdown_strings_have_every_localization() {
    let words = |locale| {
        let strings = strings_for(locale);
        [
            text!(strings, Localizable, "Pause between sides and discs"),
            text!(strings, Localizable, "Resume automatically"),
            text!(strings, Localizable, "Never"),
            text!(strings, Localizable, "After %@", "5"),
        ]
    };
    let english = words("en");
    for locale in shipped_locales().iter().filter(|locale| **locale != "en") {
        for (translated, source) in words(locale).into_iter().zip(&english) {
            assert!(
                !translated.is_empty() && translated.as_ref() != source.as_ref(),
                "{locale} uses the source wording for {source:?}"
            );
        }
    }
}

fn until() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_millis(1_767_225_605_000)
}

fn countdown(boundary: &str) -> BridgeCountdown {
    BridgeCountdown {
        key: format!("core.playback.pause.{boundary}_ended.countdown"),
        until: until(),
    }
}

fn side(letter: &str) -> BridgeSidePausePrompt {
    BridgeSidePausePrompt {
        id: "pause-1".into(),
        ended: BridgeSideHeading::Sided { side_letter: letter.into() },
        countdown: None,
    }
}

fn disc(disc: u32) -> BridgeSidePausePrompt {
    BridgeSidePausePrompt {
        id: "pause-1".into(),
        ended: BridgeSideHeading::Disc { disc },
        countdown: None,
    }
}

#[test]
fn picker_offers_every_choice() {
    assert_eq!(
        SIDE_PAUSE_CHOICES.map(|(_, seconds)| seconds),
        [None, Some(5), Some(15), Some(30), Some(45), Some(60)],
    );
    assert_eq!(SIDE_PAUSE_CHOICES[1].0.text(&strings()), "After 5 seconds");
}

#[test]
fn seconds_left_round_up() {
    let countdown = countdown("side");
    let before = |ms| until() - Duration::from_millis(ms);
    assert_eq!(countdown.seconds_left(before(5_000)), 5);
    assert_eq!(countdown.seconds_left(before(4_001)), 5);
    assert_eq!(countdown.seconds_left(before(4_000)), 4);
    assert_eq!(countdown.seconds_left(before(1)), 1);
    assert_eq!(countdown.seconds_left(until()), 0);
    assert_eq!(countdown.seconds_left(until() + Duration::from_secs(3)), 0);
}

#[test]
fn card_line_counts_down() {
    let strings = strings();
    let before = |ms| until() - Duration::from_millis(ms);
    assert_eq!(
        countdown("side").line(before(5_000), &strings),
        "The next side starts in 5 seconds."
    );
    assert_eq!(countdown("side").line(before(900), &strings), "The next side starts in 1 second.");
    assert_eq!(
        countdown("disc").line(before(15_000), &strings),
        "The next disc starts in 15 seconds."
    );
}

#[test]
fn checkbox_names_the_boundary() {
    let strings = strings();
    assert_eq!(side("A").keep_pausing(&strings), "Pause between sides");
    assert_eq!(disc(1).keep_pausing(&strings), "Pause between discs");
}

#[test]
fn title_names_the_heading() {
    let strings = strings();
    assert_eq!(side("C").title(&strings), "Side C ended");
    assert_eq!(disc(2).title(&strings), "Disc 2 ended");
}
