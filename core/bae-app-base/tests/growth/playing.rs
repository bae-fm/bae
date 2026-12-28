//! What plays in the library: a track, a preview of a file to import, and the
//! receivers that bae found on the network.

use bae_playback::renderer::{CastPicker, CastReceiver, RendererKind};
use bae_playback::tables::now::PlaybackNowRow;
use bae_playback::tables::timeline::PlaybackTimelineRow;
use bae_playback::{
    PlaybackChange, PlaybackState, PlaybackTimeline, PlayingTrack, PreviewState,
    PreviewTimelinePoint, TimelinePoint,
};
use bae_store::Store;
use bae_track_audio::PreviewTarget;

/// How long what plays is.
const LENGTH_MS: u64 = 300_000;

/// Write what the player writes while `track` and a preview play, and list one
/// receiver.
pub(crate) async fn play(store: &Store, track: &str) {
    let target = PreviewTarget::sample_range("/music/preview.flac".into(), 0, None);
    let mut now = PlaybackNowRow::new(store.clone()).await.unwrap();
    let playing = PlayingTrack { track_id: track.to_string(), duration_ms: Some(LENGTH_MS) };
    for change in [
        PlaybackChange::State(PlaybackState::Playing { track: playing }),
        PlaybackChange::Preview(PreviewState::Playing {
            target: target.clone(),
            duration_ms: LENGTH_MS,
        }),
    ] {
        now.apply(&change).await.unwrap();
    }
    let timeline = PlaybackTimeline {
        library: Some(TimelinePoint {
            track_id: track.to_string(),
            position_ms: 0,
            duration_ms: Some(LENGTH_MS),
            moving: true,
            at_ms: 0,
            seeks: 0,
        }),
        preview: Some(PreviewTimelinePoint {
            target,
            position_ms: 0,
            duration_ms: LENGTH_MS,
            moving: true,
            at_ms: 0,
            seeks: 0,
        }),
    };
    PlaybackTimelineRow::new(store.clone()).await.unwrap().write(&timeline).await.unwrap();
    let receiver = CastReceiver {
        id: "receiver".to_string(),
        name: "Receiver Name".to_string(),
        kind: RendererKind::Cast,
        model: None,
        address: "192.0.2.1".to_string(),
        takes_volume: true,
    };
    CastPicker::new(store.clone()).show(vec![receiver]).await.unwrap();
}
