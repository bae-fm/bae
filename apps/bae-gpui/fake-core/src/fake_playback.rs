use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeMediaControlPlayback, BridgePlayOutcome, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlaybackValues, BridgePreviewState, BridgeQueueStatus,
    BridgeRemotePlayback, BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{
    PlayRequest, PlaybackCommands, PlaybackSources, PlaybackWrite, PreviewCommand, TransportCommand,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue, RecordedCall};

pub(super) fn stopped_sources(line: &OwedAnswers) -> PlaybackSources {
    PlaybackSources {
        values: initial_read(
            line,
            "subscribe_playback_values",
            BridgePlaybackValues {
                state: BridgePlaybackValueState::Stopped,
                volume: 1.,
                is_muted: false,
                remote: BridgeRemotePlayback::Local,
                failure: None,
            },
        ),
        queue_status: initial_read(
            line,
            "subscribe_queue_status",
            BridgeQueueStatus {
                context: None,
                shuffled: false,
                repeat_mode: BridgeRepeatMode::Off,
                has_next: false,
                has_previous: false,
                up_next_count: 0,
                is_empty: true,
            },
        ),
        up_next: initial_read(line, "subscribe_up_next", Vec::new()),
        preview: initial_read(line, "subscribe_preview", BridgePreviewState::Idle),
        media_control: initial_read(
            line,
            "subscribe_media_control",
            BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Stopped },
        ),
        timeline: initial_read(
            line,
            "subscribe_playback_timeline",
            BridgePlaybackTimeline { library: None, preview: None },
        ),
        receivers: initial_read(line, "subscribe_cast_receivers", Vec::new()),
        picker_empty: initial_read(line, "subscribe_cast_picker_lists_nothing", true),
    }
}

fn initial_read<V: Send + 'static>(
    line: &OwedAnswers,
    name: &str,
    first: V,
) -> Arc<PulledValues<V>> {
    let read = PullQueue::new(line, name);
    read.owe(Ok(first));
    PulledValues::map(read, std::convert::identity)
}

pub struct FakePlayback {
    line: OwedAnswers,
    write: Result<(), BridgeError>,
    play: Result<BridgePlayOutcome, BridgeError>,
    preview: Result<(), BridgeError>,
}

impl FakePlayback {
    pub fn new(
        line: OwedAnswers,
        write: Result<(), BridgeError>,
        play: Result<BridgePlayOutcome, BridgeError>,
        preview: Result<(), BridgeError>,
    ) -> Self {
        Self { line, write, play, preview }
    }
}

impl PlaybackCommands for FakePlayback {
    fn transport(&self, command: TransportCommand) {
        self.line.record_infallible_with("transport", &format!("{command:?}"));
    }

    fn preview(&self, command: PreviewCommand) -> Result<(), BridgeError> {
        self.line.record(&RecordedCall::new("preview", &format!("{command:?}")))?;
        self.preview.clone()
    }

    async fn write_playback(&self, command: PlaybackWrite) -> Result<(), BridgeError> {
        self.line.call("write_playback", &format!("{command:?}"), || self.write.clone()).await
    }

    async fn play(&self, request: PlayRequest) -> Result<BridgePlayOutcome, BridgeError> {
        self.line.call("play", &format!("{request:?}"), || self.play.clone()).await
    }
}
