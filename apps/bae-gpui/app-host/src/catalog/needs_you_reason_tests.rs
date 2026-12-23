//! What a Found row waiting on the person says about why. Which reason it is, and its numbers,
//! are core's.

use std::collections::HashSet;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, NeedsYouWords, StatusTone},
    BridgeBadgeTone, BridgeNeedsYouReason, BridgePendingBadge,
};

use crate::test_strings::english;

/// Which rows wear a badge, and its tone, are core's; each badge says its own words in the tone
/// core gave it.
#[test]
fn each_badge_says_its_own_words() {
    let strings = english();
    let not_found = BridgePendingBadge::NeedsYou { reason: BridgeNeedsYouReason::NotFound };
    let badges = [
        not_found,
        BridgePendingBadge::LookupError,
        BridgePendingBadge::Error,
        BridgePendingBadge::ImportError,
    ];
    let labels = badges.map(|badge| badge.text(&strings));
    assert_eq!(labels.iter().collect::<HashSet<_>>().len(), badges.len(), "{labels:?}");
    assert_eq!(not_found.text(&strings), "Not found");
    assert_eq!(BridgePendingBadge::LookupError.text(&strings), "Lookup error");
    assert_eq!(StatusTone::from(BridgeBadgeTone::Attention), StatusTone::Warning);
    assert_eq!(StatusTone::from(BridgeBadgeTone::Failure), StatusTone::Danger);
}

#[test]
fn each_reason_has_its_own_badge() {
    let strings = english();
    let reasons = [
        BridgeNeedsYouReason::Matches { count: 3 },
        BridgeNeedsYouReason::NoTracklist,
        BridgeNeedsYouReason::NotFound,
        BridgeNeedsYouReason::NothingToLookUp,
    ];
    let badges = reasons.map(|reason| reason.badge_label(&strings));
    assert_eq!(badges.iter().collect::<HashSet<_>>().len(), reasons.len(), "{badges:?}");
    assert_eq!(badges[0], "3 matches");
}

#[test]
fn the_sentence_carries_the_numbers() {
    assert_eq!(
        BridgeNeedsYouReason::Matches { count: 4 }.sentence(&english()),
        "We found 4 releases that could be this."
    );
}

/// Keeping the folder's own draft reads "None of these" where the page offered releases, and
/// "Keep my info" where it offered none.
#[test]
fn offered_releases_decide_the_wording() {
    assert!(BridgeNeedsYouReason::Matches { count: 2 }.offered_releases());
    assert!(BridgeNeedsYouReason::NoTracklist.offered_releases());
    assert!(!BridgeNeedsYouReason::NotFound.offered_releases());
    assert!(!BridgeNeedsYouReason::NothingToLookUp.offered_releases());
}
