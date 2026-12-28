use std::time::{Duration, SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{
        side_pause_countdown_enabled, BridgeText, CountdownWords, SidePauseWords,
        SIDE_PAUSE_CHOICES,
    },
    text, BridgeCountdown, BridgeSideHeading, BridgeSidePausePrompt,
};
use bae_gpui_bae_kit_views::CountdownTimeline;
use gpui::{AppContext, TestAppContext};

use crate::test_strings::{english, strings_in};

#[test]
fn picker_follows_the_pause_setting() {
    let mut config = bae_gpui_fake_core::fake_config("library");
    config.pause_between_sides = true;
    assert!(side_pause_countdown_enabled(&config));
    config.pause_between_sides = false;
    assert!(!side_pause_countdown_enabled(&config));
}

/// The countdown's words, as `locale` has them.
fn countdown_words(locale: &str) -> [String; 4] {
    let strings = strings_in(locale);
    [
        text!(strings, Localizable, "Pause between sides and discs"),
        text!(strings, Localizable, "Resume automatically"),
        text!(strings, Localizable, "Never"),
        text!(strings, Localizable, "After %@", "5"),
    ]
    .map(|words| words.into_owned())
}

/// Each of those strings has words in `locale`, its own ones in a locale other than English.
fn assert_translated(locale: &str) {
    for (translated, source) in countdown_words(locale).into_iter().zip(countdown_words("en")) {
        assert!(!translated.is_empty(), "{locale} has no wording for {source:?}");
        assert!(
            locale == "en" || translated != source,
            "{locale} uses the source wording for {source:?}"
        );
    }
}

mod countdown_strings_have_every_localization {
    macro_rules! locales {
        ($($test:ident: $locale:literal),+) => {
            $(
                #[test]
                fn $test() {
                    super::assert_translated($locale);
                }
            )+
        };
    }

    bae_gpui_bae_kit::shipped_locale_tests!(locales);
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
    assert_eq!(SIDE_PAUSE_CHOICES[1].0.text(&english()), "After 5 seconds");
}

#[gpui::test]
fn seconds_left_round_up(cx: &mut TestAppContext) {
    let countdown = countdown("side");
    let mut left = |now| {
        let timeline = cx.new(|cx| CountdownTimeline::new(countdown.clone(), now, cx));
        timeline.read_with(cx, |timeline, _| timeline.seconds())
    };
    let before = |ms| until() - Duration::from_millis(ms);
    assert_eq!(left(before(5_000)), 5);
    assert_eq!(left(before(4_001)), 5);
    assert_eq!(left(before(4_000)), 4);
    assert_eq!(left(before(1)), 1);
    assert_eq!(left(until()), 0);
    assert_eq!(left(until() + Duration::from_secs(3)), 0);
}

#[test]
fn card_line_counts_down() {
    let strings = english();
    assert_eq!(
        countdown("side").line_with_seconds(5, &strings),
        "The next side starts in 5 seconds."
    );
    assert_eq!(
        countdown("side").line_with_seconds(1, &strings),
        "The next side starts in 1 second."
    );
    assert_eq!(
        countdown("disc").line_with_seconds(15, &strings),
        "The next disc starts in 15 seconds."
    );
}

#[test]
fn checkbox_names_the_boundary() {
    let strings = english();
    assert_eq!(side("A").keep_pausing(&strings), "Pause between sides");
    assert_eq!(disc(1).keep_pausing(&strings), "Pause between discs");
}

#[test]
fn title_names_the_heading() {
    let strings = english();
    assert_eq!(side("C").title(&strings), "Side C ended");
    assert_eq!(disc(2).title(&strings), "Disc 2 ended");
}
