use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::LibrarySessionSeed;

pub fn fake_listed_track(id: &str) -> BridgeListedTrack {
    BridgeListedTrack {
        track_id: id.into(),
        display: BridgeTrackDisplay {
            title: format!("Title {id}"),
            artist_line: Some(BridgeCreditLine {
                names: vec![BridgeCreditedName {
                    name: "Artist Name".into(),
                    join: None,
                    link: None,
                }],
            }),
            album_id: "album-1".into(),
            release_id: "release-1".into(),
            album_title: "Album Title".into(),
            cover_image: None,
        },
        duration_clock: BridgeDurationClock::of_length(180_000),
        duration_ms: 180_000,
        rating: BridgeTrackRating::Hidden,
    }
}

pub fn fake_current_track(id: &str) -> BridgeNowPlayingTrack {
    BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: id.into(), duration_ms: Some(180_000) },
        display: BridgeNowPlayingDisplay::Library { track: fake_listed_track(id) },
    }
}

pub fn fake_queue_entry(id: &str) -> BridgeQueueEntry {
    BridgeQueueEntry { entry_id: id.into(), track: fake_listed_track(id) }
}

/// Up next's answer with `entries`.
pub fn fake_up_next(entries: Vec<BridgeQueueEntry>) -> BridgeUpNext {
    let count = u32::try_from(entries.len()).expect("a queue of a few entries");
    BridgeUpNext { count, entries }
}

pub fn fake_history_play(id: &str, member: &str) -> BridgeHistoryPlay {
    BridgeHistoryPlay {
        id: id.into(),
        track: fake_listed_track("track-1"),
        started_at: 1_767_225_605_000,
        played_on: BridgeDay { year: 2026, month: 1, day: 1 },
        opens_day: true,
        member: BridgeMemberRef {
            member: member.into(),
            name: member.into(),
            initials: "M".into(),
            avatar_version: None,
        },
    }
}

pub fn fake_library(id: &str) -> BridgeLibrary {
    BridgeLibrary {
        id: id.into(),
        name: Some("Library".into()),
        path: format!("/libraries/{id}"),
        state: BridgeLibraryState::Openable { storage: None },
        is_active: false,
        offers_open: true,
    }
}

pub fn fake_config(id: &str) -> BridgeConfig {
    BridgeConfig {
        library_id: id.into(),
        library_path: format!("/libraries/{id}"),
        pause_between_sides: false,
        loudness: BridgeLoudness::Album,
        side_pause_countdown: BridgeSidePauseCountdown::Off,
        max_concurrent_uploads: 3,
        max_concurrent_downloads: 3,
        max_concurrent_transfers: 8,
        identify_automatically: true,
        import_when_identified: false,
        import_destination: BridgeImportDestination::Cloud,
        lookup_catalogs: vec![
            BridgeCatalogSources {
                catalog: BridgeLookupCatalog::MusicBrainz,
                sources: vec![BridgeCatalogSource {
                    service: BridgeCatalogService::Official,
                    availability: BridgeSourceAvailability::On,
                    can_change: false,
                }],
            },
            BridgeCatalogSources {
                catalog: BridgeLookupCatalog::Discogs,
                sources: vec![BridgeCatalogSource {
                    service: BridgeCatalogService::Official,
                    availability: BridgeSourceAvailability::NotConfigured,
                    can_change: true,
                }],
            },
        ],
        has_mirrors: false,
        has_source_to_search: true,
        discogs_key_needed: true,
        show_remaining_time: false,
        library_full_width: false,
        album_head_detail: BridgeAlbumHeadDetail::Less,
        ask_before_unpinning: true,
        save_extras: BridgeSaveExtras { embed_cover: true, cover_file: true, loudness_tags: true },
        cast_enabled: false,
        cast_transcode_format: BridgeCastTranscodeFormat::Mp3,
        mcp: BridgeMcpConfig { enabled: false, port: 47777 },
        subsonic: BridgeSubsonicConfig {
            enabled: false,
            port: 4533,
            username: String::new(),
            network: BridgeSubsonicNetwork::ThisMachine,
        },
        discogs_token_status: BridgeDiscogsTokenStatus::NotConfigured,
    }
}

pub fn fake_seed() -> LibrarySessionSeed {
    with_storage(BridgeRecordedStorage { location: None, access: None })
}

pub fn with_storage(recorded_storage: BridgeRecordedStorage) -> LibrarySessionSeed {
    use BridgeSaveFilenameValue as File;
    use BridgeSaveFolderValue as Folder;
    let flac = BridgeSavePreset {
        id: "flac".into(),
        name: "FLAC".into(),
        codec: BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource },
    };
    let empty = BridgeSaveNameNote::Invalid { error: BridgeNamePatternError::Empty };
    LibrarySessionSeed {
        uploads_paused: false,
        saving: BridgeSaving {
            save_presets: vec![flac.clone()],
            can_delete_save_preset: false,
            filename_pattern: BridgeSaveFilenamePattern {
                pieces: vec![],
                note: empty.clone(),
                add_values: Some(vec![
                    File::TrackNumber,
                    File::Title,
                    File::Artist,
                    File::Album,
                    File::AlbumYear,
                    File::ReleaseYear,
                    File::DiscNumber,
                    File::TrackTotal,
                ]),
            },
            folder_pattern: BridgeSaveFolderPattern {
                pieces: vec![],
                note: empty,
                add_values: Some(vec![
                    Folder::Artist,
                    Folder::Album,
                    Folder::AlbumYear,
                    Folder::ReleaseYear,
                    Folder::Label,
                    Folder::CatalogNumber,
                ]),
            },
            last_save_preset: flac,
        },
        recorded_storage,
    }
}

pub fn fake_alone(person: BridgeMemberRef) -> BridgeMembersView {
    BridgeMembersView {
        own: Some(BridgeLibraryMember {
            profile: Some(BridgeProfile {
                id: person.member.clone(),
                name: person.name,
                initials: person.initials,
                history_sharing: BridgeHistorySharing::Household,
                avatar_version: person.avatar_version,
            }),
            membership: BridgeMember {
                id: person.member,
                role: BridgeMemberRole::Admin,
                access: None,
                is_self: true,
                can_remove: false,
                role_change: None,
                active_devices: vec![],
                former_devices: vec![],
                active_device_count: 1,
                former_device_count: 0,
            },
        }),
        others: vec![],
        members: 1,
        devices: 1,
    }
}

/// The members of a library with two people: its owner, and `other`, a member with one device, 9.
pub fn fake_with_other_person() -> BridgeMembersView {
    let mut view = fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: "First".into(),
        initials: "F".into(),
        avatar_version: None,
    });
    let mut other = view.own.clone().expect("The fixture has an owner");
    other.membership.id = "other".into();
    other.membership.role = BridgeMemberRole::Member;
    other.membership.is_self = false;
    other.membership.active_devices.push(BridgeActiveDevice {
        id: 9,
        name: "Other device".into(),
        is_self: false,
        can_remove: true,
    });
    view.members = 2;
    view.devices = 2;
    view.others.push(other);
    view
}

pub fn fake_album_page(album_id: &str, release: &str) -> bae_gpui_bae_kit_store::AlbumDetail {
    let name = BridgeReleaseName::Named { name: format!("Edition {release}") };
    bae_gpui_bae_kit_store::AlbumDetail {
        head: BridgeAlbumHead {
            album: BridgeAlbum {
                id: album_id.into(),
                title: "Album Title".into(),
                year: None,
                is_compilation: false,
                artist_line: BridgeCreditLine { names: Vec::new() },
                primary_release_id: release.into(),
                cover: None,
            },
            rating: BridgeAlbumRating::Heart { hearted: false, hearters: None },
        },
        choices: BridgeAlbumReleaseChoices {
            releases: vec![BridgeReleaseChoice {
                id: release.into(),
                name: name.clone(),
                holds_current_track: false,
            }],
            shown_release_index: 0,
            shown_release_can_become_primary: false,
            shows_release_choices: false,
        },
        release: BridgeRelease {
            id: release.into(),
            album_id: album_id.into(),
            name,
            edition_terms: Vec::new(),
            media_terms: Vec::new(),
            pressing_details: Vec::new(),
            gallery_item_count: 0,
            playability: BridgeReleasePlayability::Playable,
            offers_playback: true,
            total_duration: None,
            cover: None,
            discogs_page: None,
        },
        track_list: BridgeAlbumTrackList { track_groups: Vec::new(), revealed_place: None },
    }
}

/// A Storage Manager row of the release `release_id`: nine files, 356 MB, with no media or
/// cover.
pub fn fake_storage_row(
    release_id: &str,
    title: &str,
    artist: &str,
    status: BridgeStorageRowStatus,
) -> BridgeStorageRow {
    let album_id = format!("album-{release_id}");
    BridgeStorageRow {
        release: BridgeReleaseSummary {
            id: release_id.into(),
            album_id: album_id.clone(),
            media_terms: None,
            storage_actions: Vec::new(),
            file_count: 9,
            total_size: 356_000_000,
            cover: None,
        },
        album: BridgeAlbum {
            id: album_id,
            title: title.into(),
            year: None,
            is_compilation: false,
            artist_line: BridgeCreditLine {
                names: vec![BridgeCreditedName { name: artist.into(), join: None, link: None }],
            },
            primary_release_id: release_id.into(),
            cover: None,
        },
        status,
        cancel_only: false,
        date_added: std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_788_090_000),
    }
}
