//! The only place a screen subscription is built. Every value a screen shows
//! comes from a coven live query (core's typed wrappers over one), from
//! coven's byte watch beside the catalog image cache's changes (what a
//! device keeps), or from a `FastValueStream`, and reaches the app by pull: the app awaits each
//! value's `next()`. Nothing here takes a channel or a closure loop.
//!
//! This file holds the pull every screen read answers through ([`PulledRead`]
//! and `pulled_read!`) and the live queries a screen follows whole; the
//! submodules hold the reads whose request a screen changes on the same live
//! query (lists, searches, details, the Storage Manager, the queue's tail, the
//! import list) and the streams (fast values, and the steps of an open, a setup
//! call or a close). `AppHandle`'s `subscribe_*` and `feed_*` calls hand out
//! the pull objects this file and its submodules build, and no other code
//! builds one.

use std::future::Future;

use bae_store::live_query::LiveValues;

use crate::types::BridgeError;

/// A core read a screen pulls from, as the bridge answers the pulls: its
/// next value, or its failure as the bridge reports it, and its end.
pub(crate) trait PulledRead: Send + Sync + 'static {
    type Value: Send + 'static;

    /// The read's next value; waits until there is one.
    fn next(&self) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send;

    /// End the read.
    fn cancel(&self) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

/// A read over one coven live query: its errors are the query's, and its end
/// can't fail.
macro_rules! live_query_read {
    ($read:ty => $value:ty $(, over [$($generics:tt)*])?) => {
        impl$(<$($generics)*>)? PulledRead for $read {
            type Value = $value;

            async fn next(&self) -> Result<$value, BridgeError> {
                <$read>::next(self).await.map_err(BridgeError::from)
            }

            async fn cancel(&self) -> Result<(), BridgeError> {
                <$read>::cancel(self).await;
                Ok(())
            }
        }
    };
}

live_query_read!(LiveValues<T> => T, over [T: Clone + PartialEq + Send + Sync + 'static]);

impl<W, V> PulledRead for crate::WatchedValues<W, V>
where
    W: Send + Sync + 'static,
    V: Send + 'static,
{
    type Value = V;

    async fn next(&self) -> Result<V, BridgeError> {
        crate::WatchedValues::next(self).await.map_err(|_ended| BridgeError::Cancelled)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::WatchedValues::cancel(self);
        Ok(())
    }
}

impl<S, L, V> PulledRead for crate::AnswerWatch<S, L, V>
where
    S: Clone + Send + Sync + 'static,
    L: Clone + PartialEq + Send + Sync + 'static,
    V: Send + Sync + 'static,
{
    type Value = V;

    async fn next(&self) -> Result<V, BridgeError> {
        crate::AnswerWatch::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::AnswerWatch::cancel(self);
        Ok(())
    }
}

live_query_read!(
    bae_store::live_query::LiveRead<Request, Value> => Value,
    over [Request: Send + Sync + 'static, Value: Send + 'static]
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidate
        => crate::live_reads::DetailSnapshot<bae_import::ImportCandidateHead, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateSummary
        => crate::live_reads::DetailSnapshot<bae_import::CandidateDraftSummary, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateAlbumArtists
        => crate::live_reads::DetailSnapshot<bae_import::ArtistField, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateTracks
        => crate::live_reads::DetailSnapshot<Vec<bae_import::TrackTableSide>, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateFiles
        => crate::live_reads::DetailSnapshot<Vec<bae_import::MappingFileRow>, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateImages
        => crate::live_reads::DetailSnapshot<Vec<bae_import::MappingImage>, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveInvalidCandidateHead
        => crate::live_reads::DetailSnapshot<bae_import::triage::InvalidRow, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveInvalidCandidateFiles
        => crate::live_reads::DetailSnapshot<Vec<bae_import::MappingFile>, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateFiledAlbum
        => crate::live_reads::DetailSnapshot<bae_import::DraftAlbum, bae_import::CandidateKey>
);

#[cfg(desktop)]
live_query_read!(
    crate::live_reads::LiveImportCandidateLeftOut
        => crate::live_reads::DetailSnapshot<bae_import::LeftOutAudio, bae_import::CandidateKey>
);

/// A screen's read as the app pulls it: `$object` holds `$inner`, a
/// [`PulledRead`], each pulled value converted to `$bridge` by `$convert`,
/// and `$make` builds it. Every value the read answers reaches the app. A
/// screen that moves its read in place adds its own exported calls on
/// `$object`.
///
/// A read that only some builds have takes its `#[cfg]` inside the braces,
/// before its doc comment, and the macro puts it on each item it makes. A
/// `#[cfg]` on the invocation would leave out the whole invocation, so the
/// typed lints, which find what a `cfg` left out by its name, would not see
/// that the build leaves out `$object` and would take a policy row naming it
/// for a row that names nothing.
macro_rules! pulled_read {
    (
        $(#[cfg($cfg:meta)])?
        $(#[doc = $doc:literal])*
        $object:ident: $inner:ty => $bridge:ty, converted by $convert:expr, built by $make:ident
    ) => {
        $(#[cfg($cfg)])?
        $(#[doc = $doc])*
        #[derive(uniffi::Object)]
        pub struct $object {
            inner: $inner,
            runtime: crate::operation_runtime::OperationRuntime,
        }

        $(#[cfg($cfg)])?
        pub(crate) fn $make(
            inner: $inner,
            runtime: crate::operation_runtime::OperationRuntime,
        ) -> std::sync::Arc<$object> {
            std::sync::Arc::new($object { inner, runtime })
        }

        $(#[cfg($cfg)])?
        pulled_read_calls! { $object => $bridge, converted by $convert }
    };
}

/// `next` and `cancel` on `$object`, whose `inner` is its [`PulledRead`],
/// for an object that holds more than its read; [`pulled_read!`] makes them
/// for every other.
macro_rules! pulled_read_calls {
    ($object:ident => $bridge:ty, converted by $convert:expr) => {
        #[uniffi::export(async_runtime = "tokio")]
        impl $object {
            /// The read's next value, the first at once. A failed read is
            /// answered as its error.
            pub async fn next(
                self: std::sync::Arc<Self>,
            ) -> Result<$bridge, crate::types::BridgeError> {
                let runtime = self.runtime.clone();
                runtime
                    .run(concat!(stringify!($object), ".next"), move || async move {
                        let value = crate::screens::PulledRead::next(&self.inner).await?;
                        Ok(($convert)(value))
                    })
                    .await
            }

            /// End the read.
            pub async fn cancel(
                self: std::sync::Arc<Self>,
            ) -> Result<(), crate::types::BridgeError> {
                let runtime = self.runtime.clone();
                runtime
                    .run(concat!(stringify!($object), ".cancel"), move || async move {
                        crate::screens::PulledRead::cancel(&self.inner).await
                    })
                    .await
            }
        }
    };
}

/// Declares the subscriptions of the lists a list kind covers: a list's view
/// and its pages, with rows of `$rows`, and its count, carrying `$extra`,
/// each with the record one pull answers. `$bridge_rows::from_core` and
/// `$bridge_extra::from_core` convert what core reads.
macro_rules! list_subscriptions {
    (
        rows: $rows:ty => $bridge_rows:ident,
        count: $extra:ty => $bridge_extra:ident,
    ) => {
        /// One delivery of a list's view: the rows of the window core keeps
        /// around the rows on screen, the first at position `start`, each next
        /// one at the position after.
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct BridgeListView {
            pub start: u64,
            pub rows: $bridge_rows,
        }

        impl BridgeListView {
            pub(crate) fn from_core(value: $crate::lists::view::ListViewValue<$rows>) -> Self {
                Self { start: value.start, rows: <$bridge_rows>::from_core(value.rows) }
            }
        }

        /// One delivery of a list's count.
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct BridgeListCount {
            /// How many rows the list has, which sizes its scroll view.
            pub rows: u64,
            /// How many distinct items the rows show: the album grid's albums,
            /// which grouped by artist show once under each of their artists,
            /// and the row count for every other list.
            pub items: u64,
            pub extra: $bridge_extra,
        }

        impl BridgeListCount {
            pub(crate) fn from_core(count: $crate::lists::values::ListCount<$extra>) -> Self {
                let $crate::lists::ListCount { rows, items, extra } = count;
                Self { rows, items, extra: <$bridge_extra>::from_core(extra) }
            }
        }

        pulled_read! {
            /// One list's view, read live: the window core keeps around the
            /// rows on screen, with the position of its first row.
            /// `set_visible` tells core which rows the screen shows, and core
            /// moves and sizes the window.
            ListViewSubscription: $crate::lists::view::ListViewHandle<$rows> => BridgeListView,
            converted by BridgeListView::from_core,
            built by list_view
        }

        #[uniffi::export]
        impl ListViewSubscription {
            /// The screen shows the rows from position `first` to position
            /// `last`.
            pub fn set_visible(&self, first: u64, last: u64) {
                self.inner.set_visible($crate::lists::view::Visible::new(first, last));
            }
        }

        pulled_read! {
            /// One page of a list, read live: the rows at the page's places as
            /// each write leaves them, none past the list's end, as a media
            /// browser shows them.
            ListPageSubscription: bae_store::live_query::LiveValues<$rows> => $bridge_rows,
            converted by <$bridge_rows>::from_core,
            built by list_page
        }

        pulled_read! {
            /// Read live how many rows a list has, with the values its count
            /// carries.
            ListCountSubscription:
                bae_store::live_query::LiveValues<$crate::lists::values::ListCount<$extra>>
                    => BridgeListCount,
            converted by BridgeListCount::from_core,
            built by list_count
        }
    };
}

impl<R: Clone + PartialEq + Send + Sync + 'static> PulledRead
    for crate::lists::view::ListViewHandle<R>
{
    type Value = crate::lists::view::ListViewValue<R>;

    async fn next(&self) -> Result<Self::Value, BridgeError> {
        crate::lists::view::ListViewHandle::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::lists::view::ListViewHandle::cancel(self);
        Ok(())
    }
}

// The submodules come after the macros above, which they use.
#[cfg(desktop)]
mod applying;
mod browse;
mod closing;
#[cfg(desktop)]
mod cover_gallery;
mod detail;
#[cfg(desktop)]
mod files;
#[cfg(desktop)]
mod folder_images;
#[cfg(desktop)]
mod import_list;
mod lists;
#[cfg(desktop)]
mod release_edit;
mod release_gallery;
mod search;
mod setup;
mod storage;
mod streams;

#[cfg(desktop)]
pub use applying::*;
pub use browse::*;
pub use closing::*;
#[cfg(desktop)]
pub use cover_gallery::*;
pub use detail::*;
#[cfg(desktop)]
pub use files::*;
#[cfg(desktop)]
pub use folder_images::*;
#[cfg(desktop)]
pub use import_list::*;
pub use lists::*;
#[cfg(desktop)]
pub use release_edit::*;
pub use release_gallery::*;
pub use search::*;
pub use setup::*;
pub use storage::*;
pub(crate) use streams::*;

pulled_read! {
    /// What playback is doing, apart from where it is in what it plays: a
    /// track the library no longer holds shows as removed until playback
    /// moves off it.
    PlaybackValuesSubscription:
        LiveValues<bae_playback::NowPlayingValues> => crate::types::BridgePlaybackValues,
    converted by crate::types::BridgePlaybackValues::from_core,
    built by playback_values
}

pulled_read! {
    /// What the system's media controls show: the library's playing track, or
    /// the file the preview player holds.
    MediaControlSubscription:
        LiveValues<bae_playback::MediaControlPlayback> => crate::types::BridgeMediaControlPlayback,
    converted by crate::types::BridgeMediaControlPlayback::from_core,
    built by media_control
}

pulled_read! {
    /// What the preview player holds: nothing, or the stretch of a file it
    /// plays or has paused.
    PreviewSubscription:
        LiveValues<bae_playback::PreviewState> => crate::types::BridgePreviewState,
    converted by crate::types::BridgePreviewState::from_core,
    built by preview
}

pulled_read! {
    /// Where playback is, for a surface that moves the position on itself:
    /// the timeline now, then each time playback leaves the line it holds.
    PlaybackTimelineSubscription:
        LiveValues<bae_playback::PlaybackTimeline> => crate::types::BridgePlaybackTimeline,
    converted by crate::types::BridgePlaybackTimeline::from_core,
    built by playback_timeline
}

pulled_read! {
    #[cfg(desktop)]
    /// How far the identifications and imports in flight have got.
    ImportCountsSubscription:
        LiveValues<bae_import::ImportCounts> => crate::types::BridgeImportCounts,
    converted by crate::types::BridgeImportCounts::from_core,
    built by import_counts
}

pulled_read! {
    #[cfg(desktop)]
    /// The identify state one candidate's pane shows.
    CandidateRuntimeSubscription:
        LiveValues<bae_import::CandidateRuntimeView>
            => crate::types::BridgeCandidateRuntimeSnapshot,
    // The read passes a closure, not the function's path, because the
    // ownership check follows the closure into the functions it calls and
    // checks the conversion as read code.
    converted by |view: bae_import::CandidateRuntimeView| {
        crate::types::BridgeCandidateRuntimeSnapshot::from_core(view)
    },
    built by candidate_runtime
}

pulled_read! {
    #[cfg(desktop)]
    /// The head of the search one candidate holds: its typed search while it
    /// holds one, and the clues the form suggests.
    CandidateSearchHeadSubscription:
        LiveValues<bae_import::SearchHead> => crate::types::BridgeSearchHead,
    converted by |head: bae_import::SearchHead| crate::types::BridgeSearchHead::from_core(head),
    built by candidate_search_head
}

pulled_read! {
    #[cfg(desktop)]
    /// Each source's part of the typed search one candidate holds.
    CandidateSearchSourcesSubscription:
        LiveValues<Vec<(bae_catalogs::catalog::LookupCatalog, bae_import::SourceSearch)>>
            => crate::types::BridgeSearchSources,
    converted by |sources: Vec<(bae_catalogs::catalog::LookupCatalog, bae_import::SourceSearch)>| {
        crate::types::BridgeSearchSources::from_core(sources)
    },
    built by candidate_search_sources
}

pulled_read! {
    #[cfg(desktop)]
    /// The match cards of the typed search one candidate holds.
    CandidateSearchCardsSubscription:
        LiveValues<Vec<bae_identify::release_group::ReleaseGroup>>
            => crate::types::BridgeSearchCards,
    converted by |groups: Vec<bae_identify::release_group::ReleaseGroup>| {
        crate::types::BridgeSearchCards::from_core(groups)
    },
    built by candidate_search_cards
}

pulled_read! {
    #[cfg(desktop)]
    /// The match cards of the identify state one candidate's pane shows.
    CandidateCardsSubscription:
        LiveValues<bae_identify::MatchCards> => crate::types::BridgeCandidateCards,
    converted by |cards: bae_identify::MatchCards| {
        crate::types::BridgeCandidateCards::from_core(cards)
    },
    built by candidate_cards
}

pulled_read! {
    #[cfg(desktop)]
    /// The network read an apply of a catalog release waits on; `None` while
    /// it waits on none.
    CatalogApplyStepSubscription:
        LiveValues<Option<bae_import::CatalogApplyStep>>
            => Option<crate::types::BridgeCatalogApplyStep>,
    converted by |step: Option<bae_import::CatalogApplyStep>| {
        step.map(crate::types::BridgeCatalogApplyStep::from_core)
    },
    built by catalog_apply_step
}

pulled_read! {
    #[cfg(feature = "cast")]
    /// The receivers the cast picker lists, one row each: the cast-to
    /// receiver first, then the rest by name. No rows when it lists nothing.
    CastReceiversSubscription:
        LiveValues<Vec<bae_playback::renderer::ListedReceiver>>
            => Vec<crate::types::BridgeListedCastReceiver>,
    converted by |receivers: Vec<bae_playback::renderer::ListedReceiver>| {
        receivers.into_iter().map(crate::types::BridgeListedCastReceiver::from_core).collect()
    },
    built by cast_receivers
}

pulled_read! {
    #[cfg(feature = "cast")]
    /// Whether the cast picker lists nothing: no receiver playback is cast to
    /// and none discovery found. A live query of its own, beside the rows.
    CastPickerListsNothingSubscription: LiveValues<bool> => bool,
    converted by |lists_nothing: bool| lists_nothing,
    built by cast_picker_lists_nothing
}

pulled_read! {
    #[cfg(desktop)]
    /// The Subsonic server besides the settings: what it is doing, the
    /// networks to choose from, and whether a password is saved.
    SubsonicSubscription:
        LiveValues<bae_app_desktop::SubsonicView> => crate::types::BridgeSubsonicView,
    converted by crate::types::BridgeSubsonicView::from_core,
    built by subsonic
}

pulled_read! {
    /// What this device keeps for the library: coven's byte measurements and
    /// the catalog image cache's, now and after each change.
    DeviceStorageSubscription:
        LiveValues<bae_app_base::DeviceStorage> => crate::types::BridgeDeviceStorage,
    converted by crate::types::BridgeDeviceStorage::from_core,
    built by device_storage
}

pulled_read! {
    /// This device's preferences for the library, as the settings screens
    /// show them.
    ConfigSubscription:
        LiveValues<crate::types::BridgeConfig> => crate::types::BridgeConfig,
    converted by |config: crate::types::BridgeConfig| config,
    built by config
}

pulled_read! {
    /// How this device saves, as the Saving settings and the save panel show
    /// it.
    SavingSubscription:
        LiveValues<crate::types::BridgeSaving> => crate::types::BridgeSaving,
    converted by |saving: crate::types::BridgeSaving| saving,
    built by saving
}

pulled_read! {
    /// The storage the library records, as the Storage and Sync settings and
    /// the invitations show it.
    RecordedStorageSubscription:
        LiveValues<crate::types::BridgeRecordedStorage> => crate::types::BridgeRecordedStorage,
    converted by |storage: crate::types::BridgeRecordedStorage| storage,
    built by recorded_storage
}

pulled_read! {
    /// One save preset as the format editor shows it, or none once the
    /// person deletes it.
    SavePresetSubscription:
        LiveValues<Option<crate::types::BridgeSavePreset>> => Option<crate::types::BridgeSavePreset>,
    converted by |preset: Option<crate::types::BridgeSavePreset>| preset,
    built by save_preset
}

pulled_read! {
    /// The save formats in the order a save panel's menu lists them, with the
    /// one its pop-up shows chosen: the format the person selected while a
    /// row holds it, else the format the last save used. One read for as long
    /// as the panel is open, whose selection moves in place.
    SaveChoiceSubscription:
        crate::app_services::LiveSaveChoice => Vec<crate::types::BridgeSaveChoiceRow>,
    converted by |rows: Vec<crate::types::BridgeSaveChoiceRow>| rows,
    built by save_choice
}

#[uniffi::export]
impl SaveChoiceSubscription {
    /// Show the format `preset_id` from now on, or the last used format
    /// while no row holds it.
    pub fn select(&self, preset_id: String) -> Result<(), BridgeError> {
        self.inner.set(preset_id).map(|_revision| ()).map_err(BridgeError::from)
    }
}

pulled_read! {
    /// The queue's status as its screens show it: what the context lane plays
    /// from, shuffle, repeat, and whether the transport can step either way.
    QueueStatusSubscription:
        LiveValues<bae_playback::QueueStatus> => crate::types::BridgeQueueStatus,
    converted by crate::types::BridgeQueueStatus::from_core,
    built by queue_status
}

pulled_read! {
    /// Up Next as its screens show it: each entry with its track, in order.
    UpNextSubscription:
        LiveValues<Vec<bae_playback::QueueItem>> => Vec<crate::types::BridgeQueueEntry>,
    converted by |items: Vec<bae_playback::QueueItem>| {
        items.into_iter().map(crate::types::BridgeQueueEntry::from_core).collect()
    },
    built by up_next
}

pulled_read! {
    /// The tracks after the playing one as the system media session lists
    /// them.
    SessionUpNextSubscription:
        LiveValues<Vec<bae_playback::QueueItem>> => Vec<crate::types::BridgeQueueEntry>,
    converted by |items: Vec<bae_playback::QueueItem>| {
        items.into_iter().map(crate::types::BridgeQueueEntry::from_core).collect()
    },
    built by session_up_next
}

pulled_read! {
    /// How many downloads are in each phase, and whether the queue is paused.
    DownloadCountsSubscription:
        LiveValues<crate::types::BridgeDownloadCounts> => crate::types::BridgeDownloadCounts,
    converted by std::convert::identity,
    built by download_counts
}

pulled_read! {
    /// What sync is doing, what it waits on, and why a start failed.
    SyncStatusSubscription:
        LiveValues<crate::types::BridgeSyncStatusSnapshot> => crate::types::BridgeSyncStatusSnapshot,
    converted by std::convert::identity,
    built by sync_status
}

pulled_read! {
    /// What the activity indicator shows: sync's failure, whether it spins
    /// and whether it shows the pause symbol.
    SyncIndicatorSubscription:
        LiveValues<crate::types::BridgeSyncIndicator> => crate::types::BridgeSyncIndicator,
    converted by std::convert::identity,
    built by sync_indicator
}

pulled_read! {
    /// Whether coven's sync state is syncing, which the Activity panel's
    /// Syncing changes line shows.
    SyncingSubscription:
        LiveValues<crate::types::BridgeSyncing> => crate::types::BridgeSyncing,
    converted by std::convert::identity,
    built by syncing
}

pulled_read! {
    /// The Activity panel's Uploading line, none while its batch holds no
    /// release.
    UploadingLineSubscription:
        LiveValues<Option<crate::types::BridgeUploadQueueActivity>>
            => Option<crate::types::BridgeUploadQueueActivity>,
    converted by std::convert::identity,
    built by uploading_line
}

pulled_read! {
    /// The Activity panel's Pinning line, none while its batch holds no
    /// release.
    PinningLineSubscription:
        LiveValues<Option<crate::types::BridgeDownloadQueueActivity>>
            => Option<crate::types::BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by pinning_line
}

pulled_read! {
    /// The Activity panel's Moving to this device line, none while its batch
    /// holds no release.
    MovingToThisDeviceLineSubscription:
        LiveValues<Option<crate::types::BridgeDownloadQueueActivity>>
            => Option<crate::types::BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by moving_to_this_device_line
}

pulled_read! {
    /// Whether the person paused uploads.
    UploadsPausedSubscription: LiveValues<bool> => bool,
    converted by |paused: bool| paused,
    built by uploads_paused
}

pulled_read! {
    /// Whether files move only on unmetered networks.
    UnmeteredOnlySubscription: LiveValues<bool> => bool,
    converted by |unmetered_only: bool| unmetered_only,
    built by unmetered_only
}

pulled_read! {
    /// The store's members and their devices.
    MembersSubscription: LiveValues<crate::types::BridgeMembership> => crate::types::BridgeMembership,
    converted by |value: crate::types::BridgeMembership| value,
    built by members
}

pulled_read! {
    /// The person using this device, the other people, and how many people and
    /// devices the library has.
    MembersViewSubscription: LiveValues<crate::types::BridgeMembersView> => crate::types::BridgeMembersView,
    converted by |value: crate::types::BridgeMembersView| value,
    built by people
}

pulled_read! {
    /// One person of the library, by member id: none once they have left.
    MemberSubscription: LiveValues<Option<crate::types::BridgeLibraryMember>> => Option<crate::types::BridgeLibraryMember>,
    converted by |value: Option<crate::types::BridgeLibraryMember>| value,
    built by person
}

pulled_read! {
    /// This device's open invites, each with what coven holds its work for,
    /// and the invites a sharing refusal ended, in the order they were made.
    InvitesSubscription: LiveValues<Vec<crate::types::BridgeInviteEntry>> => Vec<crate::types::BridgeInviteEntry>,
    converted by |value: Vec<crate::types::BridgeInviteEntry>| value,
    built by invites
}

pulled_read! {
    /// One of this device's open invites, or none.
    OpenInviteSubscription: LiveValues<Option<crate::types::BridgeInvite>> => Option<crate::types::BridgeInvite>,
    converted by |value: Option<crate::types::BridgeInvite>| value,
    built by open_invite
}

pulled_read! {
    /// The admin changes this device asked for, each until the person
    /// dismisses its outcome.
    AdminChangesSubscription: LiveValues<crate::types::BridgeAdminChanges> => crate::types::BridgeAdminChanges,
    converted by |value: crate::types::BridgeAdminChanges| value,
    built by admin_changes
}

pulled_read! {
    /// Where the pairing Add Device's sheet started is: waiting for a
    /// request, approved, ended, or forgotten once the sheet has ended it.
    AddDeviceStatusSubscription:
        LiveValues<Option<coven::AddDeviceStatus>> => crate::handle::BridgeAddDeviceStatus,
    converted by crate::handle::BridgeAddDeviceStatus::from_core,
    built by add_device_status
}

pulled_read! {
    /// The artist sections of the album grid grouped by artist: each artist's
    /// heading and where its albums start in the grid's rows.
    AlbumSectionsSubscription:
        LiveValues<Vec<crate::types::BridgeLibraryBrowseSection>> => Vec<crate::types::BridgeLibraryBrowseSection>,
    converted by std::convert::identity,
    built by album_sections
}

pulled_read! {
    /// Where an album's card is in the album grid, or none once the grid
    /// shows no such card.
    AlbumPlaceSubscription:
        LiveValues<Option<crate::types::BridgeAlbumPlace>> => Option<crate::types::BridgeAlbumPlace>,
    converted by std::convert::identity,
    built by album_place
}

pulled_read! {
    /// Every playlist this device holds, for the sidebar.
    PlaylistsSubscription:
        LiveValues<bae_views::playlists::PlaylistList> => crate::types::BridgePlaylistList,
    converted by crate::types::BridgePlaylistList::from_core,
    built by playlists
}

pulled_read! {
    /// The person's own playlists: the Add to playlist menu's targets.
    PlaylistAddTargetsSubscription:
        LiveValues<bae_views::playlists::PlaylistList> => crate::types::BridgePlaylistList,
    converted by crate::types::BridgePlaylistList::from_core,
    built by playlist_add_targets
}

pulled_read! {
    /// Whether the person can make a playlist.
    CanCreatePlaylistSubscription: LiveValues<bool> => bool,
    converted by |can_create| can_create,
    built by can_create_playlist
}

pulled_read! {
    /// How the library shows the ratings of its albums and of its tracks.
    RatingSystemsSubscription:
        LiveValues<bae_members::profiles::RatingSystemsSettings> => crate::types::BridgeRatingSystems,
    converted by crate::types::BridgeRatingSystems::from_core,
    built by rating_systems
}

pulled_read! {
    /// The library's name.
    LibraryNameSubscription: LiveValues<String> => String,
    converted by |name: String| name,
    built by library_name
}

pulled_read! {
    #[cfg(desktop)]
    /// Where each watched folder's scan stands, with an alert for each
    /// problem not among the alerts the app raised. The subscription keeps
    /// one live query while it is open, and the app sets the alerts it
    /// raised on it as it raises them; it starts with none.
    FolderScansSubscription:
        crate::live_reads::LiveFolderScans => crate::types::BridgeFolderScans,
    converted by crate::types::BridgeFolderScans::from_core,
    built by folder_scans
}

#[cfg(desktop)]
#[uniffi::export]
impl FolderScansSubscription {
    /// Read with `raised` as every alert the app raised from now on: the
    /// folder scans list no alert for a problem among them.
    pub fn set_raised(
        &self,
        raised: Vec<crate::types::BridgeFolderScanAlert>,
    ) -> Result<(), crate::types::BridgeError> {
        let raised = raised
            .into_iter()
            .map(crate::types::BridgeFolderScanAlert::into_core)
            .collect::<Result<bae_import::RaisedScanAlerts, _>>()?;
        self.inner.set(raised).map(|_revision| ()).map_err(crate::types::BridgeError::from)
    }
}

pulled_read! {
    #[cfg(desktop)]
    /// The folders being scanned, each with how many folders its scan has
    /// stored.
    ScanningFoldersSubscription:
        LiveValues<Vec<bae_import::ScanningFolder>> => Vec<crate::types::BridgeScanningFolder>,
    converted by |folders: Vec<bae_import::ScanningFolder>| {
        folders.into_iter().map(crate::types::BridgeScanningFolder::from_core).collect::<Vec<_>>()
    },
    built by scanning_folders
}
