//! Checks that the `core.*` catalog matches the keys the `bridge_*_key`
//! functions produce, in both directions, so a missing entry fails the tests
//! instead of showing a raw key.
//!
//! Each keyed enum is walked by an array of its variants and the production
//! function supplies each key, so the mapping is never copied here; a variant
//! left off an array shows up as an orphan catalog key.

use super::*;
use bae_bridge_albums::{bridge_release_playability_line, BridgeReleasePlayability};
use bae_bridge_import::*;
#[cfg(feature = "cast")]
use bae_bridge_playback::{
    bridge_airplay_code_field_key, bridge_airplay_code_message_key, BridgeAirPlayCode,
    BridgeAirPlayCodeAsked, BridgeAirPlayCodeRefused, BridgeAirPlayCodeRequest,
};
use bae_bridge_playback::{
    bridge_playback_error_reason_line, side_pause_countdown_key, BridgeAudioOutputProblem,
    BridgeCastReceiver, BridgePlaybackDiagnostic, BridgePlaybackErrorReason, BridgeRendererKind,
};
use bae_bridge_settings::{bridge_provider_sign_out_key, BridgeProviderSignOut};
use bae_bridge_sync::{bridge_sync_retry_outcome_key, BridgeSyncRetryOutcome};
use bae_types::credit_role::part::{Instrument, Voice};
use bae_types::credit_role::{CreditRoleKind, QualifierKind};

/// `core.*` keys the UI names directly rather than through a `bridge_*_key`
/// function.
const DIRECT_KEYS: &[&str] = &[
    // Storage queue summary (UI composes counts).
    "core.queue.uploading",
    "core.queue.failed",
    "core.queue.queued_to_upload",
    "core.queue.queued_to_pin",
    "core.queue.stored",
    "core.queue.pinning",
    "core.queue.pinned",
    "core.queue.moving_to_this_device",
    "core.queue.queued_to_move_to_this_device",
    "core.queue.queued_behind_move",
    "core.queue.moved_to_this_device",
    // A release gallery's cover slot, and the parts of a cover picker label
    // the surface composes (the image types are `bridge_cover_image_type_key`).
    "core.gallery.cover",
    "core.cover.label.release_group",
    // The count line under an embedded picture: the audio files that hold it.
    "core.cover.embedded.files",
    // A credit's role with its qualifiers: the UI joins the qualifiers and
    // words the role through it.
    "core.credit.qualified",
    // The count line under an artist's, composer's or playlist's name.
    "core.library.album_count",
    "core.library.work_count",
    "core.library.track_count",
    // The title of the welcome row for a library whose name can't be read.
    "core.library.name_unreadable",
    // A queue row whose release the library no longer holds.
    "core.queue.release_missing",
    "core.download.bytes_progress",
    // Transfer labels resolved by the UI.
    "core.outbox.throughput",
    // A member's or invite's S3 key, which the person deletes in the
    // provider's console: its id, and the line before removing or cancelling.
    "core.access_key.id",
    "core.access_key.forget",
    // An S3 invite's screen, and the question before cancelling an invite.
    "core.access_key.unused_invite",
    "core.invite.cancel_confirm.title",
    "core.invite.cancel_confirm.keep",
    // The words of the Sync page's Reconnect fix.
    "core.pending.action.reconnect",
    // The Activity panel.
    "core.activity.title",
    "core.activity.attention",
    "core.activity.change_not_saved",
    "core.activity.transfers",
    "core.activity.open_settings",
    "core.activity.syncing",
    "core.activity.uploading",
    "core.activity.pinning",
    "core.activity.moving_to_this_device",
    "core.activity.releases_done",
    "core.activity.downloading_metadata",
    "core.activity.metadata_people",
    "core.activity.idle",
    "core.activity.retry_now",
    // The cast picker words a lost device's end with its name.
    "core.cast.ended",
    // The recovery screens' reset warning (`bridge_recovery_lines`).
    "core.sync.reset_device.warning",
    // The notice the app shows after it resets this copy because core found another
    // installation using this device's id (`CopyResetNotice`).
    "core.sync.copy_reset.notice",
    "core.sync.copy_reset.edits",
    "core.sync.copy_reset.files",
    // The Settings fix that offers Reset from cloud.
    "core.sync.reset_from_cloud",
    // The Settings fix that scans the person's new restore code.
    "core.sync.enter_restore_code",
    // The warning before restoring over this device's copy with a code.
    "core.sync.restore_device.warning",
    // Album total playing time: the UI switches on `BridgeDurationUnits` and
    // composes the hours and minutes words through the join pattern.
    "core.duration.hours",
    "core.duration.minutes",
    "core.duration.hours_minutes",
    // A side's or disc's heading: the UI switches on `BridgeSideHeading` and
    // words a side's letters or a disc's number.
    "core.track.side",
    "core.track.disc",
    // Source-audio formatters compose these labels and numeric facts directly.
    "core.audio.label",
    "core.audio.layout.cue",
    "core.audio.layout.file",
    "core.audio.list_separator",
    // A release's labels line joins label names and catalog numbers with this.
    "core.label.list_separator",
    "core.audio.sample_rate_khz",
    "core.audio.bitrate_kbps",
    "core.audio.bit_depth",
    "core.audio.channels.count",
    "core.release.media",
    // The accessibility label of the arrow on a row whose facts came from a
    // catalog record.
    "core.identity.identified",
    // The pause alert's body, the same sentence for a side or a disc.
    "core.playback.pause.message",
    // The title the now-playing bar, the mini player and the system media
    // controls show for a removed track
    // (`BridgeNowPlayingDisplay::Removed`).
    "core.playback.removed_track",
    // A `BridgeFactTerm::Counted` part: the UI words the count and the
    // medium's label through it.
    "core.pressing.media_count",
    // Between the values of one fact a pressing's records state differently.
    "core.pressing.alternatives_separator",
    // `BridgeReleaseName::Numbered`: the UI words the number through it.
    "core.release.numbered",
    // A skipped folder's notice: the UI joins the reason and its repair advice
    // through it.
    "core.import.invalid.notice",
];

/// Every key the `bridge_*_key` functions can emit. The assertions beside the
/// loops check what neither catalog direction can see: that a value names no
/// key, or that two values share one.
fn produced_keys() -> Vec<String> {
    use bae_sync_status::SyncStatusWord as W;
    let mut keys = Vec::new();

    // bridge_transfer_action_key — every variant carries a key.
    for a in [
        BridgeReleaseStorageAction::Upload,
        BridgeReleaseStorageAction::Pin,
        BridgeReleaseStorageAction::Unpin,
        BridgeReleaseStorageAction::MoveToThisDevice,
    ] {
        keys.push(bridge_transfer_action_key(a));
    }

    // bridge_queue_wait_key, bridge_upload_queue_wait_key and
    // bridge_metadata_wait_key — every variant carries a key.
    for wait in [
        BridgeMetadataWait::Offline,
        BridgeMetadataWait::MusicBrainzBusy,
        BridgeMetadataWait::Retrying { at_ms: 0 },
    ] {
        keys.push(bridge_metadata_wait_key(wait));
    }
    for wait in [BridgeQueueWait::Paused, BridgeQueueWait::Offline] {
        keys.push(bridge_queue_wait_key(wait));
    }
    for wait in [
        BridgeUploadQueueWait::Paused,
        BridgeUploadQueueWait::Offline,
        BridgeUploadQueueWait::Metered,
        BridgeUploadQueueWait::Retrying { at_ms: 0 },
    ] {
        keys.push(bridge_upload_queue_wait_key(wait));
    }

    // bridge_sheet_refused_codec_key — one key, no variants to walk.
    keys.push(bridge_sheet_refused_codec_key());

    // BridgeSharingRefusal::loc_key — every variant carries a key.
    for refusal in [
        BridgeSharingRefusal::InvalidAddress,
        BridgeSharingRefusal::EmailUnverified,
        BridgeSharingRefusal::TeamSharingOff,
        BridgeSharingRefusal::PlanWithoutSharing,
        BridgeSharingRefusal::TooManyMembers,
    ] {
        keys.push(refusal.loc_key().into());
    }

    // bridge_network_folder_watch_key — one key, no variants to walk.
    keys.push(bridge_network_folder_watch_key());

    // bridge_sheet_binding_offer_key — an offered file needs no reason.
    for o in [
        BridgeSheetBindingOffer::Offered,
        BridgeSheetBindingOffer::RefusedCodec { codec: String::new() },
        BridgeSheetBindingOffer::RefusedTiming,
        BridgeSheetBindingOffer::RefusedUnreadable,
    ] {
        keys.extend(bridge_sheet_binding_offer_key(o));
    }
    assert!(bridge_sheet_binding_offer_key(BridgeSheetBindingOffer::Offered).is_none());

    // bridge_audio_channels_key — only 1 and 2 carry words.
    for channels in [1_i64, 2] {
        keys.extend(bridge_audio_channels_key(channels));
    }
    assert!(bridge_audio_channels_key(6).is_none());

    // bridge_cover_image_type_key — every variant carries a key.
    for image_type in [
        BridgeCoverImageType::Front,
        BridgeCoverImageType::Back,
        BridgeCoverImageType::Booklet,
        BridgeCoverImageType::Medium,
        BridgeCoverImageType::Obi,
        BridgeCoverImageType::Spine,
        BridgeCoverImageType::Track,
        BridgeCoverImageType::Liner,
        BridgeCoverImageType::Sticker,
        BridgeCoverImageType::Poster,
        BridgeCoverImageType::Watermark,
        BridgeCoverImageType::Raw,
        BridgeCoverImageType::Matrix,
        BridgeCoverImageType::Top,
        BridgeCoverImageType::Bottom,
        BridgeCoverImageType::Tray,
        BridgeCoverImageType::Other,
    ] {
        keys.push(bridge_cover_image_type_key(image_type));
    }

    // bridge_credit_join_key — every recognized join carries a key; a written
    // join names none.
    for join in [
        BridgeCreditJoin::Featuring,
        BridgeCreditJoin::Ampersand,
        BridgeCreditJoin::And,
        BridgeCreditJoin::With,
        BridgeCreditJoin::Versus,
    ] {
        keys.extend(bridge_credit_join_key(join));
    }
    assert!(bridge_credit_join_key(BridgeCreditJoin::Unrecognized { text: " / ".to_string() })
        .is_none());

    // credit_role_key and credit_qualifier_key — every role and
    // qualifier bae names carries a key; a performer of no named part is
    // worded as the performer role.
    for kind in CreditRoleKind::ALL {
        keys.push(credit_role_key(*kind));
    }
    keys.push(PERFORMER_KEY.to_string());
    for kind in QualifierKind::ALL {
        keys.push(credit_qualifier_key(*kind));
    }
    // Every instrument on MusicBrainz's list and every voice bae names.
    for instrument in Instrument::all() {
        keys.push(credit_instrument_key(instrument));
    }
    for voice in Voice::all() {
        keys.push(credit_voice_key(voice));
    }

    // bridge_cloud_provider_label_key — None (local-only) and S3 carry keys.
    for p in [None, Some(BridgeCloudProvider::S3)] {
        keys.extend(bridge_cloud_provider_label_key(p));
    }
    // The brand-name providers render their own names, so they name no key.
    for p in
        [BridgeCloudProvider::Dropbox, BridgeCloudProvider::OneDrive, BridgeCloudProvider::CloudKit]
    {
        assert!(bridge_cloud_provider_label_key(Some(p)).is_none());
    }

    // bridge_invalid_reason_key and bridge_invalid_reason_advice_key — every
    // variant carries both keys.
    for r in [
        BridgeInvalidReason::SameName { name: "Track.flac".to_string() },
        BridgeInvalidReason::DamagedAudio { count: 2 },
        BridgeInvalidReason::DeepAudio { name: "album.wav".to_string(), bits: 64 },
        BridgeInvalidReason::NoValidAudio,
    ] {
        keys.push(bridge_invalid_reason_key(r.clone()));
        keys.push(bridge_invalid_reason_advice_key(r));
    }

    // bridge_audio_damage_key — every variant carries a key.
    for damage in [BridgeAudioDamage::Empty, BridgeAudioDamage::Unreadable] {
        keys.push(bridge_audio_damage_key(damage));
    }

    // bridge_unusable_barcode_key — every variant carries a key.
    for reason in [
        BridgeUnusableBarcode::NotACode,
        BridgeUnusableBarcode::TooShort,
        BridgeUnusableBarcode::Placeholder,
        BridgeUnusableBarcode::StoreInternal,
    ] {
        keys.push(bridge_unusable_barcode_key(reason));
    }

    // bridge_folder_check_key — every variant carries a key.
    for folder_check in [
        BridgeFolderCheck::SourceTracksUnknown,
        BridgeFolderCheck::MediumDisagrees { folder: BridgeMediumConflict::CdRip },
        BridgeFolderCheck::MediumDisagrees {
            folder: BridgeMediumConflict::NotCdAudio { sample_rate_hz: None },
        },
    ] {
        keys.push(bridge_folder_check_key(&folder_check));
    }

    // bridge_prepare_step_key — every variant carries a key.
    for step in [
        BridgePrepareStep::Queued,
        BridgePrepareStep::ValidatingSourceFiles,
        BridgePrepareStep::MusicBrainzBusy,
    ] {
        keys.push(bridge_prepare_step_key(step));
    }

    // bridge_import_phase_key — every variant carries a key.
    for phase in [
        BridgeImportPhase::ReadingFiles,
        BridgeImportPhase::MeasuringLoudness,
        BridgeImportPhase::Finalizing,
    ] {
        keys.push(bridge_import_phase_key(phase));
    }

    // BridgeValidationReason::loc_key — every variant carries a key.
    for reason in [
        BridgeValidationReason::EmptyAlbumTitle,
        BridgeValidationReason::NoAlbumPerson,
        BridgeValidationReason::EmptyPersonName,
        BridgeValidationReason::InvalidYear,
    ] {
        keys.push(reason.loc_key().to_string());
    }

    // bridge_lookup_failure_key and bridge_catalog_failure_key — every variant
    // produces a catalog key from each.
    for f in [
        BridgeLookupFailure::Network,
        BridgeLookupFailure::Provider { status: Some(503) },
        BridgeLookupFailure::Provider { status: None },
        BridgeLookupFailure::Timeout,
    ] {
        keys.push(bridge_lookup_failure_key(f.clone()));
        keys.push(bridge_catalog_failure_key(f));
    }

    keys.extend(error_categories::keys());
    keys.extend(pending_subject_messages().into_iter().map(|message| message.key));
    for reason in [
        PendingReasonKind::Missing,
        PendingReasonKind::Waits,
        PendingReasonKind::KeyUnavailable,
        PendingReasonKind::UpdateRequired,
        PendingReasonKind::NoStorage,
        PendingReasonKind::Storage,
        PendingReasonKind::Refused,
        PendingReasonKind::WritesRefused,
        PendingReasonKind::ProviderPending,
        PendingReasonKind::AccountInUse,
        PendingReasonKind::AccessRemains,
        PendingReasonKind::FileUnavailable,
        PendingReasonKind::FileChanged,
        PendingReasonKind::FileLost,
        PendingReasonKind::Failed,
        PendingReasonKind::Rejected,
        PendingReasonKind::Cleanup,
        PendingReasonKind::Paused,
        PendingReasonKind::Removed,
        PendingReasonKind::MemberKeysReplaced,
    ] {
        keys.push(reason.key().to_string());
    }
    for status in [
        W::NotSynced,
        W::SettingUpStorage,
        W::Syncing,
        W::WaitingToSync,
        W::Synced,
        W::OfflineWithUnsentChanges,
        W::Offline,
        W::UpdateNeeded,
        W::SignedOut(coven::CloudProvider::Dropbox),
        W::SignedOut(coven::CloudProvider::OneDrive),
        W::SignedOut(coven::CloudProvider::CloudKit),
        W::SignedOut(coven::CloudProvider::S3),
        W::DeviceNeedsReset,
        W::NewRestoreCode,
        W::NoAccess,
        W::FolderMissing,
        W::ClockWrong,
        W::RemovedFromTheLibrary,
        W::StorageFull,
        W::SyncFailed,
    ] {
        let shown = bae_bridge_shared::BridgeSyncShown::from_core(bae_sync_status::SyncShown {
            status,
            tone: bae_sync_status::SyncTone::Neutral,
            cause: None,
            fix: None,
            last_synced: None,
        });
        keys.push(shown.status_key);
        keys.push(shown.short_status_key);
    }
    keys.extend(sync_cause_messages().into_iter().map(|message| message.key));
    for outcome in [
        BridgeSyncRetryOutcome::Synced,
        BridgeSyncRetryOutcome::Failed { error: BridgeError::Cancelled },
        BridgeSyncRetryOutcome::CoolingDown { until: std::time::UNIX_EPOCH },
        BridgeSyncRetryOutcome::NotSyncing,
    ] {
        keys.extend(bridge_sync_retry_outcome_key(&outcome));
    }
    for outcome in [
        BridgePlayOutcome::Playing,
        BridgePlayOutcome::PlayingWithoutReleases { count: 1 },
        BridgePlayOutcome::PlayingWithoutTracks { count: 1 },
        BridgePlayOutcome::NothingToPlay,
        BridgePlayOutcome::StartMissing,
    ] {
        keys.extend(bridge_play_outcome_key(&outcome));
    }

    for instruction in [
        BridgeProviderSignOut::RemoveAppAccess { provider: BridgeCloudProvider::Dropbox },
        BridgeProviderSignOut::RemoveFromAppleAccount,
    ] {
        keys.push(bridge_provider_sign_out_key(instruction));
    }
    // bridge_upload_step_key — each variant carries a key.
    for step in [
        BridgeUploadStep::WaitingForFile { file_name: String::new() },
        BridgeUploadStep::Sending,
        BridgeUploadStep::Queued,
    ] {
        keys.push(bridge_upload_step_key(step));
    }
    // BridgeOpenProgress — each step carries a key.
    for step in [BridgeOpenStep::Rebuilding, BridgeOpenStep::Migrating] {
        keys.push(BridgeOpenProgress::new(step, 0, 0).key);
    }
    // BridgeLoadProgress — each step carries a key.
    for step in [
        BridgeLoadStep::FindingKeys,
        BridgeLoadStep::StreamingLibrary,
        BridgeLoadStep::StreamingCircle,
        BridgeLoadStep::Installing,
        BridgeLoadStep::InstallingSlots,
        BridgeLoadStep::Reading,
        BridgeLoadStep::Applying,
    ] {
        keys.push(BridgeLoadProgress::new(step, 0, 0).key);
    }
    // BridgeSetupProgress — each step carries a key.
    for step in [
        BridgeSetupStep::FinishingRemovals,
        BridgeSetupStep::RemovingLibraries,
        BridgeSetupStep::ForgettingRestoreCodes,
        BridgeSetupStep::ForgettingDeviceSecrets,
        BridgeSetupStep::ClearingAppData,
        BridgeSetupStep::CreatingLibrary,
        BridgeSetupStep::SettingUpLibrary,
        BridgeSetupStep::ConnectingStorage,
    ] {
        keys.push(BridgeSetupProgress::new(step, 0, 0).key);
    }
    // BridgeStorageSetupProgress — each step carries a key; a loading
    // step's is the load step's, covered above.
    for step in [
        coven::StorageSetupStep::CheckingLocation,
        coven::StorageSetupStep::DetectingSettings,
        coven::StorageSetupStep::PreparingZone,
        coven::StorageSetupStep::ReadingAccount,
        coven::StorageSetupStep::Connecting,
        coven::StorageSetupStep::CreatingStore,
        coven::StorageSetupStep::RecordingAccess,
    ] {
        keys.push(
            BridgeStorageSetupProgress::from_core(coven::Progress { step, done: 0, total: 1 }).key,
        );
    }
    // BridgeClosingProgress — each step carries a key.
    for step in [
        BridgeClosingStep::StoppingServers,
        BridgeClosingStep::StoppingPlayback,
        BridgeClosingStep::StoppingImports,
        BridgeClosingStep::FinishingWork,
        BridgeClosingStep::ClosingStore,
        BridgeClosingStep::LeavingLibrary,
        BridgeClosingStep::DeletingFiles,
    ] {
        keys.push(BridgeClosingProgress::new(step).key);
    }
    // bridge_recovery_lines — the recovery screens' words.
    let lines = bridge_recovery_lines();
    keys.extend([
        lines.device_reset_required,
        lines.reset_unfinished,
        lines.restore_unfinished,
        lines.deletion_unfinished,
    ]);
    // bridge_entity_not_found_key — every variant carries a key.
    keys.push(bridge_entity_not_found_key(BridgeEntityKind::Library));

    // bridge_error_line_key — Cancelled has no line; the others must match
    // the per-part key functions above, whose loops already pushed the keys.
    for e in [
        BridgeError::Cancelled,
        BridgeError::ShuttingDown,
        BridgeError::NotFound { entity: BridgeEntityKind::Library, id: "a".to_string() },
        BridgeError::internal(""),
    ] {
        let expected: Option<String> = match &e {
            BridgeError::Cancelled | BridgeError::ShuttingDown => None,
            BridgeError::NotFound { entity, .. } => Some(bridge_entity_not_found_key(*entity)),
            BridgeError::Diagnostic { category, .. } => {
                Some(bridge_error_category_key(category.clone()))
            }
        };
        assert_eq!(bridge_error_line_key(&e), expected);
    }

    // bridge_playback_error_reason_line — Diagnostic's line is its category's.
    keys.extend(playback_error_reason_lines().into_iter().map(|message| message.key));
    let diagnostic = BridgePlaybackErrorReason::Diagnostic {
        failure: BridgePlaybackDiagnostic::Renderer,
        detail: String::new(),
    };
    assert_eq!(
        bridge_playback_error_reason_line(&diagnostic).key,
        bridge_error_category_key(BridgeErrorCategory::Renderer)
    );

    keys.extend(playability_messages().into_iter().map(|message| message.key));
    keys.extend(catalog_apply_step_lines().into_iter().map(|message| message.key));

    for ended in [
        BridgeSideHeading::Sided { side_letter: "A".to_string() },
        BridgeSideHeading::Disc { disc: 1 },
    ] {
        keys.push(bridge_side_pause_title_key(ended.clone()));
        keys.push(side_pause_countdown_key(&ended));
        keys.push(bridge_side_pause_keep_pausing_key(ended));
    }

    // The pressing vocabularies — every region, status and packaging carries
    // a key; a medium or a Discogs detail carries one where it is a word, and
    // is printed as its term where it is a name, a size or a file type.
    keys.extend(bridge_regions().into_iter().map(bridge_region_key));
    // A country with a short form its language commonly uses is worded
    // through the catalog.
    for code in bridge_country_codes() {
        if let BridgeFactTerm::Worded { label: BridgeTermLabel::Localized { key } } =
            bridge_area_term(BridgeReleaseArea::Country { code })
        {
            keys.push(key);
        }
    }
    keys.extend(bridge_release_statuses().into_iter().map(bridge_release_status_key));
    keys.extend(bridge_packagings().into_iter().map(bridge_packaging_key));
    for label in bae_types::pressing::Medium::ALL
        .iter()
        .map(|medium| bridge_medium_label(BridgeMedium::from_core(*medium)))
        .chain(
            bae_types::pressing::DiscogsDetail::ALL
                .iter()
                .map(|detail| bridge_discogs_detail_label(BridgeDiscogsDetail::from_core(*detail))),
        )
    {
        if let BridgeTermLabel::Localized { key } = label {
            keys.push(key);
        }
    }
    assert_eq!(
        bridge_medium_label(BridgeMedium::Cd),
        BridgeTermLabel::Verbatim { text: "CD".to_string() }
    );
    assert_eq!(
        bridge_discogs_detail_label(BridgeDiscogsDetail::Size12In),
        BridgeTermLabel::Verbatim { text: "12\"".to_string() }
    );

    // bridge_airplay_code_message_key and bridge_airplay_code_field_key, over
    // every request.
    #[cfg(feature = "cast")]
    for code in [BridgeAirPlayCode::Pin, BridgeAirPlayCode::Password] {
        for why in [
            BridgeAirPlayCodeAsked::FirstPairing,
            BridgeAirPlayCodeAsked::EveryCast,
            BridgeAirPlayCodeAsked::PairingLost,
        ] {
            for last_try in [
                None,
                Some(BridgeAirPlayCodeRefused::WrongCode),
                Some(BridgeAirPlayCodeRefused::WrongShape),
            ] {
                let request = BridgeAirPlayCodeRequest { code, why, last_try };
                keys.push(bridge_airplay_code_message_key(request));
                keys.extend(bridge_airplay_code_field_key(request));
            }
        }
    }
    keys
}

/// Every pending subject's message, one per subject and operation kind.
fn pending_subject_messages() -> Vec<BridgeMessage> {
    use bae_sync_status::PendingSubjectName as S;
    use coven::OperationKind as O;
    let operations = [
        O::CreateStore,
        O::RenameStore,
        O::AddDevice,
        O::SetRole,
        O::SetAccess,
        O::RemoveMember,
        O::RemoveDevice,
        O::RenameCircle,
        O::RemoveCircleMember,
        O::RetainSequence,
        O::RetainFiles,
        O::WriteSnapshot,
        O::SchemaChange,
        O::Reset,
        O::ReloadFromSnapshot,
        O::RequiredReload,
        O::RotateKey,
        O::SendKeyCopy,
        O::CreateCircle,
        O::AddCircleMember,
        O::DeleteCircle,
        O::Invite,
        O::ApproveJoin,
        O::RevokeAccess,
        O::ReplaceMemberKeys,
        O::StorageSetup,
        O::SetUpStorage,
        O::Pairing,
    ];
    [
        S::File,
        S::LocalChanges,
        S::LibraryChanges,
        S::KeyCopy,
        S::Snapshot,
        S::Retention,
        S::LibraryData,
        S::CircleData,
        S::Connection,
    ]
    .into_iter()
    .chain(operations.map(S::Operation))
    .map(subject_message)
    .collect()
}

/// The line of every step an apply of a catalog release waits on.
fn catalog_apply_step_lines() -> Vec<BridgeMessage> {
    let catalog = BridgeCatalog::Discogs;
    [
        BridgeCatalogApplyStep::ReadingRelease { catalog },
        BridgeCatalogApplyStep::FetchingCover { catalog },
        BridgeCatalogApplyStep::MusicBrainzBusy,
    ]
    .into_iter()
    .map(bridge_catalog_apply_step_line)
    .collect()
}

/// Every playability's line: none for a release this device can play, or
/// whose originals the disk hasn't answered for.
fn playability_messages() -> Vec<BridgeMessage> {
    let name = || "Device Name".to_string();
    [
        BridgeReleasePlayability::Playable,
        BridgeReleasePlayability::OnOtherDevice {
            device: BridgeOtherDevice::Active { name: name() },
        },
        BridgeReleasePlayability::OnOtherDevice {
            device: BridgeOtherDevice::Former {
                name: name(),
                state: BridgeFormerDeviceState::Removed,
            },
        },
        BridgeReleasePlayability::OnOtherDevice {
            device: BridgeOtherDevice::Former {
                name: name(),
                state: BridgeFormerDeviceState::Replaced,
            },
        },
    ]
    .iter()
    .filter_map(bridge_release_playability_line)
    .collect()
}

/// The keyed playback failure lines: one for each actionable reason, a release
/// on another device naming it.
fn playback_error_reason_lines() -> Vec<BridgeMessage> {
    let name = || "Device Name".to_string();
    [
        BridgePlaybackErrorReason::SyncDisconnected,
        BridgePlaybackErrorReason::OnOtherDevice {
            device: BridgeOtherDevice::Active { name: name() },
        },
        BridgePlaybackErrorReason::OnOtherDevice {
            device: BridgeOtherDevice::Former {
                name: name(),
                state: BridgeFormerDeviceState::Removed,
            },
        },
        BridgePlaybackErrorReason::OnOtherDevice {
            device: BridgeOtherDevice::Former {
                name: name(),
                state: BridgeFormerDeviceState::Replaced,
            },
        },
        BridgePlaybackErrorReason::OriginalMissing,
        BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::DeviceUnavailable,
        },
        BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::UnsupportedFormat,
        },
        BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::AirPlayRefused,
        },
        BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::AirPlayPairingLost {
                receiver: BridgeCastReceiver {
                    id: "5855CA1A2B3C".to_string(),
                    name: name(),
                    kind: BridgeRendererKind::AirPlay,
                    model: None,
                    address: "192.168.1.40".to_string(),
                    takes_volume: true,
                },
            },
        },
    ]
    .iter()
    .map(bridge_playback_error_reason_line)
    .collect()
}

/// Every cause a sync state gives, as a UI makes it messages: the cause's own,
/// then its countdown's, which takes the seconds left as its argument.
fn sync_cause_messages() -> Vec<BridgeMessage> {
    use bae_sync_status::SyncCauseLine as C;
    [
        C::FolderMissing(coven::CloudProvider::S3),
        C::FolderMissing(coven::CloudProvider::Dropbox),
        C::FolderMissing(coven::CloudProvider::OneDrive),
        C::FolderMissing(coven::CloudProvider::CloudKit),
        C::Retrying { provider: coven::CloudProvider::Dropbox, at: std::time::UNIX_EPOCH },
        C::Retrying { provider: coven::CloudProvider::S3, at: std::time::UNIX_EPOCH },
        C::ProviderWait { provider: coven::CloudProvider::Dropbox, until: std::time::UNIX_EPOCH },
        C::ProviderWait { provider: coven::CloudProvider::S3, until: std::time::UNIX_EPOCH },
        C::UpdateBae,
        C::StorageFull(coven::CloudProvider::Dropbox),
        C::StorageFull(coven::CloudProvider::S3),
        C::FileMissingOrChanged,
        C::DeviceDiskDenied,
        C::ProviderError {
            provider: coven::CloudProvider::Dropbox,
            detail: Some("Internal server error".to_string()),
        },
        C::ProviderError {
            provider: coven::CloudProvider::S3,
            detail: Some("Internal server error".to_string()),
        },
        C::ProviderError { provider: coven::CloudProvider::Dropbox, detail: None },
        C::ProviderError { provider: coven::CloudProvider::S3, detail: None },
        C::DataDamaged,
    ]
    .into_iter()
    .flat_map(|cause| {
        let BridgeSyncCause::Message { message, countdown } = BridgeSyncCause::from_core(cause)
        else {
            panic!("a cause with a catalog message is a Message");
        };
        let countdown = countdown.map(|countdown| BridgeMessage {
            key: countdown.key,
            args: vec![BridgeMessageArg { name: "seconds".to_string(), value: "42".into() }],
        });
        std::iter::once(message).chain(countdown)
    })
    .chain(new_code_made_on())
    .collect()
}

/// The sentence naming the device a new restore code was made on.
fn new_code_made_on() -> Option<BridgeMessage> {
    let cause =
        bae_sync_status::SyncCauseLine::EnterNewRestoreCode { device: Some("iPhone".into()) };
    match BridgeSyncCause::from_core(cause) {
        BridgeSyncCause::EnterNewRestoreCode { made_on } => made_on,
        other => panic!("a new restore code is its own cause, not {other:?}"),
    }
}

/// Each case is a removal and the bridge's value for it, which the platform
/// words.
macro_rules! removals {
    ($($name:ident: $removal:ident, $worded:ident;)*) => {
        $(
            #[test]
            fn $name() {
                let cause = bae_sync_status::SyncCauseLine::Removed(coven::Removal::$removal);
                assert_eq!(
                    BridgeSyncCause::from_core(cause),
                    BridgeSyncCause::Removed { removal: BridgeSyncRemoval::$worded }
                );
            }
        )*
    };
}

removals! {
    a_removed_device_is_the_platforms_to_word: Device, Device;
    a_never_admitted_device_is_worded_as_a_removed_one: NeverAdmitted, Device;
    a_removed_member_is_the_platforms_to_word: Member, Member;
}

#[test]
fn an_offline_device_is_the_platforms_to_word() {
    let cause = bae_sync_status::SyncCauseLine::Offline { unsent_changes: false };
    assert_eq!(
        BridgeSyncCause::from_core(cause),
        BridgeSyncCause::Offline { unsent_changes: false }
    );
}

#[test]
fn an_offline_device_with_unsent_changes_is_the_platforms_to_word() {
    let cause = bae_sync_status::SyncCauseLine::Offline { unsent_changes: true };
    assert_eq!(
        BridgeSyncCause::from_core(cause),
        BridgeSyncCause::Offline { unsent_changes: true }
    );
}

/// The causes that name the device reach a UI as themselves, not as a
/// catalog message, so each platform words them.
#[test]
fn device_causes_are_the_platforms_to_word() {
    use bae_sync_status::SyncCauseLine as C;
    assert_eq!(
        BridgeSyncCause::from_core(C::AwaitingFreshCopy),
        BridgeSyncCause::AwaitingFreshCopy
    );
    assert_eq!(BridgeSyncCause::from_core(C::ClockWrong), BridgeSyncCause::ClockWrong);
    assert_eq!(
        BridgeSyncCause::from_core(C::NoAccess(coven::CloudProvider::Dropbox)),
        BridgeSyncCause::NoAccess { provider: bae_bridge_shared::BridgeCloudProvider::Dropbox }
    );
    assert_eq!(BridgeSyncCause::from_core(C::DeviceDiskFull), BridgeSyncCause::DeviceDiskFull);
    assert_eq!(
        BridgeSyncCause::from_core(C::DeviceKeysUnreadable),
        BridgeSyncCause::DeviceKeysUnreadable
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::BaeProblemOnDevice),
        BridgeSyncCause::BaeProblemOnDevice
    );
    assert_eq!(BridgeSyncCause::from_core(C::DeviceReplaced), BridgeSyncCause::DeviceReplaced);
    assert_eq!(
        BridgeSyncCause::from_core(C::EnterNewRestoreCode { device: None }),
        BridgeSyncCause::EnterNewRestoreCode { made_on: None }
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::EnterNewRestoreCode { device: Some("iPhone".into()) }),
        BridgeSyncCause::EnterNewRestoreCode {
            made_on: Some(BridgeMessage {
                key: "core.sync.cause.new_code_made_on".into(),
                args: vec![BridgeMessageArg::new("device", "iPhone".into())],
            })
        }
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::SignedOut(coven::CloudProvider::Dropbox)),
        BridgeSyncCause::SignedOut { provider: bae_bridge_shared::BridgeCloudProvider::Dropbox }
    );
}

fn catalog() -> bae_loc::Catalog {
    bae_loc::Catalog::from_toml(include_str!("../../loc/catalog.toml")).expect("catalog parses")
}

/// Missing-key direction: every produced key and every direct-reference key
/// has a catalog entry.
#[test]
fn every_produced_key_exists_in_catalog() {
    let cat = catalog();
    for key in produced_keys().iter().map(String::as_str).chain(DIRECT_KEYS.iter().copied()) {
        assert!(
            cat.messages.contains_key(key),
            "catalog missing `{key}` — a key fn or DIRECT_KEYS produces it but the entry is gone"
        );
    }
}

/// A voice's English wording is MusicBrainz's name for it with the first letter
/// capitalised, but for the general voice, which reads "Vocals".
#[test]
fn a_voice_is_worded_in_english_as_musicbrainz_names_it() {
    let cat = catalog();
    for voice in Voice::all() {
        let name = voice.name();
        let expected = if voice == Voice::general() {
            "Vocals".to_string()
        } else {
            let mut letters = name.chars();
            let first = letters.next().expect("a voice has a name");
            format!("{}{}", first.to_uppercase(), letters.as_str())
        };
        assert_eq!(cat.messages[&credit_voice_key(voice)].value, expected, "{}", voice.id());
    }
}

/// An instrument's English wording is MusicBrainz's name for it with the first
/// letter capitalised, so the catalog and the list stay one set of names.
#[test]
fn an_instrument_is_worded_in_english_as_musicbrainz_names_it() {
    let cat = catalog();
    for instrument in Instrument::all() {
        let name = instrument.name();
        let mut letters = name.chars();
        let first = letters.next().expect("an instrument has a name");
        let expected = format!("{}{}", first.to_uppercase(), letters.as_str()).replace('\'', "’");
        assert_eq!(
            cat.messages[&credit_instrument_key(instrument)].value,
            expected,
            "{}",
            instrument.id()
        );
    }
}

/// Orphan direction: every `core.*` catalog entry is produced by a key fn
/// or listed in `DIRECT_KEYS`. The catalog holds the AirPlay keys whatever
/// the features, and only a build with `cast` has the functions that produce
/// them.
#[cfg(feature = "cast")]
#[test]
fn no_orphan_core_keys() {
    let cat = catalog();
    let mut accounted: std::collections::HashSet<String> = produced_keys().into_iter().collect();
    accounted.extend(DIRECT_KEYS.iter().map(|k| k.to_string()));

    let orphans: Vec<_> = cat
        .messages
        .keys()
        .filter(|key| key.starts_with("core.") && !accounted.contains(*key))
        .collect();
    assert!(orphans.is_empty(), "catalog keys without a producer: {orphans:?}");
}

/// A subject, playability or apply step message names its arguments as its source
/// message does and in the same order, since Apple's catalog takes them by
/// position.
#[test]
fn message_arguments_follow_the_source_message() {
    let cat = catalog();
    for message in pending_subject_messages()
        .into_iter()
        .chain(playability_messages())
        .chain(playback_error_reason_lines())
        .chain(catalog_apply_step_lines())
        .chain(sync_cause_messages())
    {
        let source = &cat.messages[&message.key].value;
        let expected = bae_loc::mf1::referenced_args(
            &bae_loc::mf1::parse(source).expect("source message parses"),
        );
        let names: Vec<_> = message.args.iter().map(|arg| arg.name.clone()).collect();
        assert_eq!(names, expected, "`{}` arguments", message.key);
    }
}

#[path = "loc_key_coverage_tests/error_categories.rs"]
mod error_categories;
