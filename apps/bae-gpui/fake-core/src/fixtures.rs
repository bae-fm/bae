use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::LibrarySessionSeed;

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
            BridgeLookupCatalogSetting {
                catalog: BridgeLookupCatalog::MusicBrainz,
                availability: BridgeSourceAvailability::On,
                can_change: false,
            },
            BridgeLookupCatalogSetting {
                catalog: BridgeLookupCatalog::Discogs,
                availability: BridgeSourceAvailability::NotConfigured,
                can_change: true,
            },
        ],
        has_source_to_search: true,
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
        discogs_usable: false,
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
