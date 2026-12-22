use std::rc::Rc;

use bae_bridge::AppHandle;
use bae_bridge_playback::{
    BridgeListedCastReceiver, BridgeMediaControlPlayback, BridgePlaybackTimeline,
    BridgePlaybackValues, BridgePreviewState, BridgeQueueEntry, BridgeQueueStatus,
};
use bae_bridge_transfers::BridgeDownloadCounts;
use bae_gpui_bae_kit::{
    BridgeConfig, BridgeDownloadQueueActivity, BridgeError, BridgeRecordedStorage, BridgeSaving,
    BridgeSyncIndicator, BridgeSyncStatusSnapshot, BridgeSyncing, BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::Context;

type Apply<T, V> = fn(&mut T, Result<V, BridgeError>);

macro_rules! common_reads {
    ($( $field:ident: $applies:ident, $start:ident, $stop:ident {
        $( $concern:ident: $value:ty => $area:ident . $open:ident ),+ $(,)?
    }),+ $(,)?) => {
        $(
            pub struct $applies<T> {
                $(pub $concern: Apply<T, $value>,)+
            }
        )+

        /// Live concerns the session keeps open independently of a screen.
        pub struct CommonSubscriptions {
            count: UnansweredCount,
            on_cancel_error: Rc<dyn Fn(BridgeError)>,
            $($field: Vec<ScreenSubscription>,)+
        }

        impl CommonSubscriptions {
            pub fn new(count: UnansweredCount, on_cancel_error: impl Fn(BridgeError) + 'static) -> Self {
                Self { count, on_cancel_error: Rc::new(on_cancel_error), $($field: Vec::new(),)+ }
            }

            $(
                pub fn $start<T: 'static>(&mut self, handle: &AppHandle, apply: $applies<T>, cx: &Context<T>) {
                    if !self.$field.is_empty() {
                        return;
                    }
                    $(
                        let source = handle.$area().$open();
                        let end = source.clone();
                        let values = PulledValues::new(move || source.clone().next(), move || end.clone().cancel());
                        let mut read = ScreenSubscription::default();
                        let on_cancel_error = self.on_cancel_error.clone();
                        read.start(values, &self.count, cx, apply.$concern, move |error| on_cancel_error(error));
                        self.$field.push(read);
                    )+
                }

                pub fn $stop(&mut self) -> Vec<SubscriptionEnd> {
                    self.$field.drain(..).map(|mut read| read.stop()).collect()
                }
            )+
        }
    }
}

common_reads! {
    playback: PlaybackApplies, start_playback, stop_playback {
        values: BridgePlaybackValues => playback.subscribe_playback_values,
        timeline: BridgePlaybackTimeline => playback.subscribe_playback_timeline,
        queue_status: BridgeQueueStatus => playback.subscribe_queue_status,
        media_control: BridgeMediaControlPlayback => playback.subscribe_media_control,
        up_next: Vec<BridgeQueueEntry> => playback.subscribe_up_next,
        preview: BridgePreviewState => playback.subscribe_preview,
    },
    cast: CastApplies, start_cast, stop_cast {
        receivers: Vec<BridgeListedCastReceiver> => playback.subscribe_cast_receivers,
        lists_nothing: bool => playback.subscribe_cast_picker_lists_nothing,
    },
    settings: SettingsApplies, start_settings, stop_settings {
        config: BridgeConfig => settings.subscribe_config,
        saving: BridgeSaving => settings.subscribe_saving,
        recorded_storage: BridgeRecordedStorage => settings.subscribe_recorded_storage,
    },
    sync: SyncApplies, start_sync, stop_sync {
        status: BridgeSyncStatusSnapshot => sync.subscribe_sync_status,
        indicator: BridgeSyncIndicator => sync.subscribe_sync_indicator,
        syncing: BridgeSyncing => sync.subscribe_syncing,
        uploads: Option<BridgeUploadQueueActivity> => sync.subscribe_uploading_line,
        pins: Option<BridgeDownloadQueueActivity> => sync.subscribe_pinning_line,
        moves: Option<BridgeDownloadQueueActivity> => sync.subscribe_moving_to_this_device_line,
        uploads_paused: bool => sync.subscribe_uploads_paused,
    },
    transfers: TransfersApplies, start_transfers, stop_transfers {
        downloads: BridgeDownloadCounts => transfers.subscribe_download_counts,
    },
}
