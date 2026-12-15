use super::*;
use bae_bridge_shared::{BridgeCountdown, BridgeSideHeading};

#[test]
fn pregap_clock_crosses_the_bridge_in_both_time_modes() {
    let elapsed_mode = bridge_seek_bar(-1_001, Some(100_000), false);
    let remaining_mode = bridge_seek_bar(-1_001, Some(100_000), true);

    assert_eq!(remaining_mode.leading, elapsed_mode.leading);
    assert!(elapsed_mode.leading.negative);
    assert_eq!(elapsed_mode.leading.minutes, 0);
    assert_eq!(elapsed_mode.leading.seconds, 2);
}

#[test]
fn side_pause_prompt_carries_the_ended_disc_and_a_countdown_to_the_next() {
    use bae_playback::{PlaybackSideCountdown, PlaybackSidePausePrompt};

    let resumes_at = bae_util::timestamp::parse_rfc3339("2026-01-01T00:00:05Z").unwrap();
    let prompt = BridgeSidePausePrompt::from_core(PlaybackSidePausePrompt {
        id: "next:disc 1".to_string(),
        ended: bae_types::mediums::SideHeading::Disc { disc: 1 },
        countdown: Some(PlaybackSideCountdown { resumes_at }),
    });

    assert_eq!(
        prompt,
        BridgeSidePausePrompt {
            id: "next:disc 1".to_string(),
            ended: BridgeSideHeading::Disc { disc: 1 },
            countdown: Some(BridgeCountdown {
                key: "core.playback.pause.disc_ended.countdown".to_string(),
                until: std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_767_225_605),
            }),
        }
    );
}
