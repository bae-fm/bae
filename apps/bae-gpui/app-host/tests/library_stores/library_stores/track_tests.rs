use bae_gpui_bae_kit::{BridgeDurationClock, BridgeStars, BridgeTrackRating};
use bae_gpui_bae_kit_store::Track;

fn track(position: &str, mine: Option<BridgeStars>) -> Track {
    Track {
        id: "track-1".into(),
        title: "Track Title".into(),
        duration_clock: BridgeDurationClock::of_length(180_000),
        display_artist: None,
        position_text: position.into(),
        rating: BridgeTrackRating::Stars { mine },
        current: None,
    }
}

#[test]
fn stores_core_rendered_position_text() {
    assert_eq!(track("A", None).position_text, "A");
}

#[test]
fn carries_stars() {
    assert_eq!(
        track("1", Some(BridgeStars::Four)).rating,
        BridgeTrackRating::Stars { mine: Some(BridgeStars::Four) }
    );
}
