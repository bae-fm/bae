//! What a read spreads to read this device's `preferences` row and its save
//! presets. Other crates read them through these.

// The `preferences` row.
coven::fragment!(
    StoredPreferences complete {
        discogs_key: Option<crate::DiscogsValidation>,
        replay_gain_mode: crate::ReplayGainMode,
        save_embed_cover: bool,
        save_cover_file: bool,
        save_loudness_tags: bool,
        pause_between_sides: bool,
        side_pause_countdown_seconds: Option<crate::SidePauseCountdown>,
        max_concurrent_uploads: std::num::NonZeroU32,
        max_concurrent_downloads: std::num::NonZeroU32,
        show_remaining_time: bool,
        library_full_width: bool,
        album_head_detail: crate::AlbumHeadDetail,
        ask_before_unpinning: bool,
        import_destination: crate::ImportDestination,
        identify_automatically: bool,
        import_when_identified: bool,
        ask_musicbrainz_mirror: Option<bool>,
        ask_musicbrainz_official: Option<bool>,
        ask_discogs_mirror: Option<bool>,
        ask_discogs_official: Option<bool>,
        musicbrainz_first: Option<String>,
        discogs_first: Option<String>,
        cast_enabled: bool,
        cast_transcode_format: crate::CastTranscodeFormat,
        mcp_enabled: bool,
        mcp_port: u16,
        subsonic_enabled: bool,
        subsonic_port: u32
    },
    r#"
    SELECT stored.discogs_key, stored.replay_gain_mode,
        stored.save_embed_cover, stored.save_cover_file, stored.save_loudness_tags,
        stored.pause_between_sides, stored.side_pause_countdown_seconds,
        stored.max_concurrent_uploads, stored.max_concurrent_downloads,
        stored.show_remaining_time, stored.library_full_width, stored.album_head_detail,
        stored.ask_before_unpinning,
        stored.import_destination, stored.identify_automatically,
        stored.import_when_identified, stored.ask_musicbrainz_mirror,
        stored.ask_musicbrainz_official, stored.ask_discogs_mirror, stored.ask_discogs_official,
        stored.musicbrainz_first, stored.discogs_first,
        stored.cast_enabled, stored.cast_transcode_format, stored.mcp_enabled, stored.mcp_port,
        stored.subsonic_enabled, stored.subsonic_port, stored.subsonic_username,
        stored.subsonic_network, stored.subsonic_network_interface, stored.last_save_preset,
        stored.filename_pattern_error, stored.filename_pattern_character,
        stored.folder_pattern_error, stored.folder_pattern_character
    FROM preferences AS stored
"#
);

// Each save preset, with its place in the order the settings list them.
coven::fragment!(
    SavePresetRows complete,
    r#"
    SELECT preset.id, preset.name, preset.codec, preset.bit_depth, preset.bitrate_kbps,
        preset.position
    FROM save_preset AS preset
"#
);

// The save presets whose ids `wanted` holds, in the order the settings list
// them: one row, whatever the number of presets.
coven::fragment!(
    SavePresetsAmong with wanted(id TEXT) {
        struct SavePresetColumns {
            id: String,
            name: String,
            codec: String,
            bit_depth: Option<String>,
            bitrate_kbps: Option<u32>
        }
        save_presets: json<Vec<SavePresetColumns>>
    },
    r#"
    SELECT json_group_array(json_object(
               'id', preset.id, 'name', preset.name, 'codec', preset.codec,
               'bit_depth', preset.bit_depth, 'bitrate_kbps', preset.bitrate_kbps)
               ORDER BY preset.position) AS save_presets
    FROM wanted
    JOIN save_preset AS preset ON preset.id = wanted.id
"#
);

// Every save preset.
coven::fragment!(
    StoredSavePresets,
    r#"
    SELECT every.*
    FROM @crate::fragments::SavePresetsAmong(wanted: (SELECT held.id FROM save_preset AS held))
        AS every
"#
);

// The pieces of the file name pattern and of the folder name pattern, each in
// order: one row, whatever their number.
coven::fragment!(
    StoredNamePatterns {
        struct NameTokenColumns { value: Option<String>, text: Option<String> }
        filename_tokens: json<Vec<NameTokenColumns>>,
        folder_tokens: json<Vec<NameTokenColumns>>
    },
    r#"
    SELECT
        (SELECT json_group_array(json_object('value', token.value, 'text', token.text)
                    ORDER BY token.position)
         FROM save_filename_token AS token) AS filename_tokens,
        (SELECT json_group_array(json_object('value', token.value, 'text', token.text)
                    ORDER BY token.position)
         FROM save_folder_token AS token) AS folder_tokens
"#
);
