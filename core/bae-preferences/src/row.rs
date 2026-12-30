//! This device's `preferences` row and its save presets: read by what each
//! setting decides, edited one write at a time by the setters, and carried into
//! the copy a restore over this device's copy puts in its place.
//!
//! Its tables are `row.sql`. The fragments that read them are in
//! `fragments.rs`.

use super::{
    AlbumHeadDetail, CastTranscodeFormat, CatalogChoices, DiscogsValidation,
    IdentificationPreferences, ImportDestination, LookupCatalogPreferences, McpConfig, NamePattern,
    NamePatternError, NamePiece, Preferences, PreferencesError, ReplayGainMode, SaveBitDepth,
    SaveCodec, SaveExtras, SaveFilenameValue, SaveFolderValue, SaveNamePatternDetails, SavePreset,
    SaveSettings, SidePauseCountdown, SubsonicConfig, SubsonicNetwork,
};
use crate::fragments::{NameTokenColumns, SavePresetColumns, SavePresetsAmong, StoredPreferences};
use bae_catalogs::sources::CatalogService;
use bae_store::WriteContext;
use bae_store::{statement_row, DbError, Store, WriteStatements};
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
// How this device saves: every save preset, the name patterns' pieces and the
// preset the last save used.
coven::fragment!(
    StoredSaveSettings,
    r#"
    SELECT presets.*, patterns.*, last_used.*
    FROM @crate::fragments::StoredSavePresets AS presets
    JOIN @crate::fragments::StoredNamePatterns AS patterns ON 1
    JOIN @crate::fragments::SavePresetsAmong(wanted: (
        SELECT stored.last_save_preset AS id FROM preferences AS stored)) AS last_used ON 1
"#
);

// The `preferences` row's settings, the ones every view reads.
coven::read!(
    PreferencesRead,
    r#"
    SELECT preferences.* FROM @crate::fragments::StoredPreferences AS preferences
"#
);

// How this device saves, which the Saving settings and the save panel show.
coven::read!(
    SaveSettingsRead,
    r#"
    SELECT saving.* FROM @crate::row::StoredSaveSettings AS saving
"#
);

coven::write!(SetLastSavePreset(id: &'p str), r#"UPDATE preferences SET last_save_preset = :id"#);

coven::write!(DeleteSavePresets, r#"DELETE FROM save_preset"#);

coven::write!(
    InsertSavePreset(
        id: &'p str,
        position: i64,
        name: &'p str,
        codec: &'static str,
        bit_depth: Option<&'static str>,
        bitrate_kbps: Option<u32>,
    ),
    r#"
    INSERT INTO save_preset (id, position, name, codec, bit_depth, bitrate_kbps)
    VALUES (:id, :position, :name, :codec, :bit_depth, :bitrate_kbps)
"#
);

coven::write!(
    SetFilenamePatternVerdict(error: Option<&'static str>, character: Option<&'p str>),
    r#"UPDATE preferences SET filename_pattern_error = :error, filename_pattern_character = :character"#
);

coven::write!(
    SetFolderPatternVerdict(error: Option<&'static str>, character: Option<&'p str>),
    r#"UPDATE preferences SET folder_pattern_error = :error, folder_pattern_character = :character"#
);

coven::write!(DeleteFilenameTokens, r#"DELETE FROM save_filename_token"#);

coven::write!(
    InsertFilenameToken(position: i64, value: Option<&'static str>, text: Option<&'p str>),
    r#"INSERT INTO save_filename_token (position, value, text) VALUES (:position, :value, :text)"#
);

coven::write!(DeleteFolderTokens, r#"DELETE FROM save_folder_token"#);

coven::write!(
    InsertFolderToken(position: i64, value: Option<&'static str>, text: Option<&'p str>),
    r#"INSERT INTO save_folder_token (position, value, text) VALUES (:position, :value, :text)"#
);

// Every column of the `preferences` row.
coven::write!(
    UpdatePreferences(
        discogs_key: Option<&'static str>,
        replay_gain_mode: &'static str,
        save_embed_cover: bool,
        save_cover_file: bool,
        save_loudness_tags: bool,
        pause_between_sides: bool,
        side_pause_countdown_seconds: Option<i64>,
        max_concurrent_uploads: u32,
        max_concurrent_downloads: u32,
        show_remaining_time: bool,
        library_full_width: bool,
        album_head_detail: &'static str,
        ask_before_unpinning: bool,
        import_destination: &'static str,
        identify_automatically: bool,
        import_when_identified: bool,
        ask_musicbrainz_mirror: Option<bool>,
        ask_musicbrainz_official: Option<bool>,
        ask_discogs_mirror: Option<bool>,
        ask_discogs_official: Option<bool>,
        musicbrainz_first: Option<&'static str>,
        discogs_first: Option<&'static str>,
        cast_enabled: bool,
        cast_transcode_format: &'static str,
        mcp_enabled: bool,
        mcp_port: u16,
        subsonic_enabled: bool,
        subsonic_port: u32,
        subsonic_username: &'p str,
        subsonic_network: &'static str,
        subsonic_network_interface: Option<&'p str>,
    ),
    r#"
    UPDATE preferences
    SET discogs_key = :discogs_key, replay_gain_mode = :replay_gain_mode,
        save_embed_cover = :save_embed_cover,
        save_cover_file = :save_cover_file, save_loudness_tags = :save_loudness_tags,
        pause_between_sides = :pause_between_sides,
        side_pause_countdown_seconds = :side_pause_countdown_seconds,
        max_concurrent_uploads = :max_concurrent_uploads,
        max_concurrent_downloads = :max_concurrent_downloads,
        show_remaining_time = :show_remaining_time, library_full_width = :library_full_width,
        album_head_detail = :album_head_detail, ask_before_unpinning = :ask_before_unpinning, import_destination = :import_destination,
        identify_automatically = :identify_automatically,
        import_when_identified = :import_when_identified,
        ask_musicbrainz_mirror = :ask_musicbrainz_mirror,
        ask_musicbrainz_official = :ask_musicbrainz_official,
        ask_discogs_mirror = :ask_discogs_mirror, ask_discogs_official = :ask_discogs_official,
        musicbrainz_first = :musicbrainz_first, discogs_first = :discogs_first,
        cast_enabled = :cast_enabled,
        cast_transcode_format = :cast_transcode_format, mcp_enabled = :mcp_enabled,
        mcp_port = :mcp_port, subsonic_enabled = :subsonic_enabled,
        subsonic_port = :subsonic_port, subsonic_username = :subsonic_username,
        subsonic_network = :subsonic_network,
        subsonic_network_interface = :subsonic_network_interface
"#
);

/// This device's preferences for the library.
pub async fn preferences(store: &Store) -> Result<Preferences, DbError> {
    store.read(|sql| preferences_on(&sql)).await
}

/// How this device saves.
pub async fn save_settings(store: &Store) -> Result<SaveSettings, DbError> {
    store.read(|sql| save_settings_on(&sql)).await
}

/// Follow this device's preferences: the first value at once, then one
/// after each write that changes them.
pub fn subscribe_preferences(store: &Store) -> coven::LiveQuery<Preferences, bae_store::DbError> {
    store.subscribe_row(PreferencesReadParams {}).process(|row| preferences_of(row.preferences))
}

/// The owner of the `preferences` row: the one place it is written, one
/// edit at a time.
#[derive(Clone)]
pub struct PreferencesRow {
    store: Store,
}

impl PreferencesRow {
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// Hand the stored transfer limits to the open store, as opening it
    /// does; this is what a change after open does.
    pub(crate) async fn apply_transfer_limits(&self) -> Result<(), PreferencesError> {
        self.store.set_transfer_limits(crate::preferences(&self.store).await?.transfer_limits());
        Ok(())
    }

    /// Edit the preferences in one write. `edit` is handed the stored
    /// preferences and may refuse the change, which then writes nothing; a
    /// change that leaves them as they were writes nothing either.
    pub async fn edit(
        &self,
        edit: impl FnOnce(&mut Preferences) -> Result<(), PreferencesError> + Send + 'static,
    ) -> Result<(), PreferencesError> {
        self.edit_settings(|sql| preferences_on(sql), edit, write_preferences_on).await
    }

    /// Record `preset`, one of the stored presets, as the format the last
    /// save used, which the next save starts with. The schema refuses a
    /// preset no stored preset has the id of, so the last-used format is
    /// never dangling.
    pub async fn set_last_save_preset(&self, preset: SavePreset) -> Result<(), PreferencesError> {
        self.edit_save_settings(move |saving| {
            saving.last_save_preset = preset;
            Ok(())
        })
        .await
    }

    /// Edit how this device saves in one write, as [`Self::edit`] edits the
    /// preferences.
    pub async fn edit_save_settings<R: Send + 'static>(
        &self,
        edit: impl FnOnce(&mut SaveSettings) -> Result<R, PreferencesError> + Send + 'static,
    ) -> Result<R, PreferencesError> {
        self.edit_settings(|sql| save_settings_on(sql), edit, write_save_settings_on).await
    }

    async fn edit_settings<T: Clone, R: Send + 'static>(
        &self,
        read: impl FnOnce(&WriteContext<'_>) -> Result<T, DbError> + Send + 'static,
        edit: impl FnOnce(&mut T) -> Result<R, PreferencesError> + Send + 'static,
        write: impl FnOnce(&WriteContext<'_>, &T, &T) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<R, PreferencesError> {
        self.store
            .call(move |sql| {
                let stored = read(sql)?;
                let mut edited = stored.clone();
                let answer = match edit(&mut edited) {
                    Ok(answer) => answer,
                    Err(refused) => return Ok(Err(refused)),
                };
                write(sql, &stored, &edited)?;
                Ok(Ok(answer))
            })
            .await?
    }
}

fn preferences_on(sql: &impl bae_store::ReadStatements) -> Result<Preferences, DbError> {
    preferences_of(statement_row(sql, &PreferencesReadParams {})?.preferences)
}

fn save_settings_on(sql: &impl bae_store::ReadStatements) -> Result<SaveSettings, DbError> {
    save_settings_of(statement_row(sql, &SaveSettingsReadParams {})?.saving)
}

/// How this device saves as [`StoredSaveSettings`] holds it.
fn save_settings_of(rows: StoredSaveSettings) -> Result<SaveSettings, DbError> {
    let StoredSaveSettings { presets, patterns, last_used } = rows;
    let last_save_preset = one_save_preset(last_used)?
        .ok_or_else(|| invalid("last_save_preset", "a preset that no longer exists"))?;
    let presets = presets
        .every
        .save_presets
        .into_iter()
        .map(SavePresetColumns::preset)
        .collect::<Result<_, _>>()?;
    Ok(SaveSettings {
        presets,
        filename_pattern: pattern_of(patterns.filename_tokens)?,
        folder_pattern: pattern_of(patterns.folder_tokens)?,
        last_save_preset,
    })
}

/// This device's preferences as [`StoredPreferences`] holds them.
fn preferences_of(stored: StoredPreferences) -> Result<Preferences, DbError> {
    let subsonic_network =
        stored_subsonic_network(stored.subsonic_network, stored.subsonic_network_interface)?;
    Ok(Preferences {
        discogs: stored.discogs_key,
        replay_gain_mode: stored.replay_gain_mode,
        save_extras: SaveExtras {
            embed_cover: stored.save_embed_cover,
            cover_file: stored.save_cover_file,
            loudness_tags: stored.save_loudness_tags,
        },
        pause_between_sides: stored.pause_between_sides,
        side_pause_countdown: SidePauseCountdown::stored(stored.side_pause_countdown_seconds),
        max_concurrent_uploads: stored.max_concurrent_uploads,
        max_concurrent_downloads: stored.max_concurrent_downloads,
        show_remaining_time: stored.show_remaining_time,
        library_full_width: stored.library_full_width,
        album_head_detail: stored.album_head_detail,
        ask_before_unpinning: stored.ask_before_unpinning,
        import_destination: stored.import_destination,
        identification: IdentificationPreferences {
            automatic: stored.identify_automatically,
            import_when_identified: stored.import_when_identified,
            catalogs: LookupCatalogPreferences {
                musicbrainz: stored_catalog_choices(
                    stored.ask_musicbrainz_mirror,
                    stored.ask_musicbrainz_official,
                    stored.musicbrainz_first,
                )?,
                discogs: stored_catalog_choices(
                    stored.ask_discogs_mirror,
                    stored.ask_discogs_official,
                    stored.discogs_first,
                )?,
            },
        },
        cast_enabled: stored.cast_enabled,
        cast_transcode_format: stored.cast_transcode_format,
        mcp: McpConfig { enabled: stored.mcp_enabled, port: stored.mcp_port },
        subsonic: SubsonicConfig {
            enabled: stored.subsonic_enabled,
            port: stored.subsonic_port,
            username: stored.subsonic_username,
            network: subsonic_network,
        },
    })
}

/// The preset of `presets`, which a read of the presets under one id
/// returned; none when no preset has the id.
fn one_save_preset(presets: SavePresetsAmong) -> Result<Option<SavePreset>, DbError> {
    presets.save_presets.into_iter().next().map(SavePresetColumns::preset).transpose()
}

impl SavePresetColumns {
    /// The preset the columns of one `save_preset` row hold.
    pub fn preset(self) -> Result<SavePreset, DbError> {
        let SavePresetColumns { id, name, codec, bit_depth, bitrate_kbps } = self;
        Ok(SavePreset {
            codec: stored_codec(&codec, bit_depth.as_deref(), bitrate_kbps)?,
            id,
            name,
        })
    }
}

/// The codec that a `save_preset` row's `codec`, `bit_depth` and
/// `bitrate_kbps` columns hold.
pub fn stored_codec(
    codec: &str,
    bit_depth: Option<&str>,
    bitrate_kbps: Option<u32>,
) -> Result<SaveCodec, DbError> {
    let bit_depth = || match bit_depth {
        Some("same_as_source") => Ok(SaveBitDepth::SameAsSource),
        Some("bits_16") => Ok(SaveBitDepth::Bits16),
        other => Err(invalid("bit_depth", other)),
    };
    let bitrate_kbps = || bitrate_kbps.ok_or_else(|| invalid("bitrate_kbps", bitrate_kbps));
    Ok(match codec {
        "flac" => SaveCodec::Flac { bit_depth: bit_depth()? },
        "wav" => SaveCodec::Wav { bit_depth: bit_depth()? },
        "aiff" => SaveCodec::Aiff { bit_depth: bit_depth()? },
        "mp3" => SaveCodec::Mp3 { bitrate_kbps: bitrate_kbps()? },
        "aac" => SaveCodec::Aac { bitrate_kbps: bitrate_kbps()? },
        "opus_ogg" => SaveCodec::OpusOgg { bitrate_kbps: bitrate_kbps()? },
        _ => return Err(invalid("codec", codec)),
    })
}

/// One catalog's choices as the `preferences` row's columns for it hold them:
/// the switch of each of its sources, and which comes first.
pub fn stored_catalog_choices(
    mirror: Option<bool>,
    official: Option<bool>,
    first: Option<String>,
) -> Result<CatalogChoices, DbError> {
    let first = first
        .map(|first| {
            CatalogService::from_column(&first)
                .ok_or_else(|| invalid("the source asked first", first))
        })
        .transpose()?;
    Ok(CatalogChoices { mirror, official, first })
}

/// The Subsonic server's network as the `subsonic_network` and
/// `subsonic_network_interface` columns hold it.
pub fn stored_subsonic_network(
    network: String,
    interface: Option<String>,
) -> Result<SubsonicNetwork, DbError> {
    match (network.as_str(), interface) {
        ("this_machine", None) => Ok(SubsonicNetwork::ThisMachine),
        ("every", None) => Ok(SubsonicNetwork::Every),
        ("interface", Some(interface)) => Ok(SubsonicNetwork::Interface(interface)),
        (other, _) => Err(invalid("subsonic_network", other)),
    }
}

/// Decode the file name pattern and its verdict, and derive its choices and preview.
pub fn stored_filename_pattern(
    tokens: Vec<NameTokenColumns>,
    error: Option<&str>,
    character: Option<&str>,
    codec: &SaveCodec,
) -> Result<SaveNamePatternDetails<SaveFilenameValue>, DbError> {
    let pattern = pattern_of::<SaveFilenameValue>(tokens)?;
    let error = NamePatternError::from_stored(error, character)?;
    Ok(pattern.into_details(error, codec))
}

/// Decode the folder name pattern and its verdict, and derive its choices and preview.
pub fn stored_folder_pattern(
    tokens: Vec<NameTokenColumns>,
    error: Option<&str>,
    character: Option<&str>,
) -> Result<SaveNamePatternDetails<SaveFolderValue>, DbError> {
    let pattern = pattern_of::<SaveFolderValue>(tokens)?;
    let error = NamePatternError::from_stored(error, character)?;
    Ok(pattern.into_details(error))
}

fn bit_depth_column(bit_depth: SaveBitDepth) -> &'static str {
    match bit_depth {
        SaveBitDepth::SameAsSource => "same_as_source",
        SaveBitDepth::Bits16 => "bits_16",
    }
}

/// Write what `edited` changed of `stored`: the row's columns.
fn write_preferences_on(
    sql: &WriteContext<'_>,
    stored: &Preferences,
    edited: &Preferences,
) -> rusqlite::Result<()> {
    if edited == stored {
        return Ok(());
    }
    let Preferences {
        discogs,
        replay_gain_mode,
        save_extras,
        pause_between_sides,
        side_pause_countdown,
        max_concurrent_uploads,
        max_concurrent_downloads,
        show_remaining_time,
        library_full_width,
        album_head_detail,
        ask_before_unpinning,
        import_destination,
        identification,
        cast_enabled,
        cast_transcode_format,
        mcp,
        subsonic,
    } = edited;
    sql.run(&UpdatePreferencesParams {
        discogs_key: discogs.map(|state| match state {
            DiscogsValidation::Unvalidated => "unvalidated",
            DiscogsValidation::Valid => "valid",
            DiscogsValidation::Rejected => "rejected",
        }),
        replay_gain_mode: match replay_gain_mode {
            ReplayGainMode::Off => "off",
            ReplayGainMode::Track => "track",
            ReplayGainMode::Album => "album",
        },
        save_embed_cover: save_extras.embed_cover,
        save_cover_file: save_extras.cover_file,
        save_loudness_tags: save_extras.loudness_tags,
        pause_between_sides: *pause_between_sides,
        side_pause_countdown_seconds: side_pause_countdown
            .duration()
            .map(|duration| duration.as_secs() as i64),
        max_concurrent_uploads: max_concurrent_uploads.get(),
        max_concurrent_downloads: max_concurrent_downloads.get(),
        show_remaining_time: *show_remaining_time,
        library_full_width: *library_full_width,
        album_head_detail: match album_head_detail {
            AlbumHeadDetail::Less => "less",
            AlbumHeadDetail::More => "more",
        },
        ask_before_unpinning: *ask_before_unpinning,
        import_destination: match import_destination {
            ImportDestination::ThisDevice => "this_device",
            ImportDestination::Cloud => "cloud",
        },
        identify_automatically: identification.automatic,
        import_when_identified: identification.import_when_identified,
        ask_musicbrainz_mirror: identification.catalogs.musicbrainz.mirror,
        ask_musicbrainz_official: identification.catalogs.musicbrainz.official,
        ask_discogs_mirror: identification.catalogs.discogs.mirror,
        ask_discogs_official: identification.catalogs.discogs.official,
        musicbrainz_first: identification.catalogs.musicbrainz.first.map(CatalogService::as_str),
        discogs_first: identification.catalogs.discogs.first.map(CatalogService::as_str),
        cast_enabled: *cast_enabled,
        cast_transcode_format: match cast_transcode_format {
            CastTranscodeFormat::Mp3 => "mp3",
            CastTranscodeFormat::Wav => "wav",
        },
        mcp_enabled: mcp.enabled,
        mcp_port: mcp.port,
        subsonic_enabled: subsonic.enabled,
        subsonic_port: subsonic.port,
        subsonic_username: &subsonic.username,
        subsonic_network: match &subsonic.network {
            SubsonicNetwork::ThisMachine => "this_machine",
            SubsonicNetwork::Interface(_) => "interface",
            SubsonicNetwork::Every => "every",
        },
        subsonic_network_interface: match &subsonic.network {
            SubsonicNetwork::Interface(interface) => Some(interface.as_str()),
            SubsonicNetwork::ThisMachine | SubsonicNetwork::Every => None,
        },
    })?;
    Ok(())
}

/// Write what `edited` changed of `stored`: the presets whole when any of
/// them changed, each name pattern whole when it changed, and the last used
/// preset.
fn write_save_settings_on(
    sql: &WriteContext<'_>,
    stored: &SaveSettings,
    edited: &SaveSettings,
) -> rusqlite::Result<()> {
    if edited.presets != stored.presets {
        sql.run(&DeleteSavePresetsParams {})?;
        for (position, preset) in edited.presets.iter().enumerate() {
            let (codec, bit_depth, bitrate_kbps) = match preset.codec {
                SaveCodec::Flac { bit_depth } => ("flac", Some(bit_depth_column(bit_depth)), None),
                SaveCodec::Wav { bit_depth } => ("wav", Some(bit_depth_column(bit_depth)), None),
                SaveCodec::Aiff { bit_depth } => ("aiff", Some(bit_depth_column(bit_depth)), None),
                SaveCodec::Mp3 { bitrate_kbps } => ("mp3", None, Some(bitrate_kbps)),
                SaveCodec::Aac { bitrate_kbps } => ("aac", None, Some(bitrate_kbps)),
                SaveCodec::OpusOgg { bitrate_kbps } => ("opus_ogg", None, Some(bitrate_kbps)),
            };
            sql.run(&InsertSavePresetParams {
                id: &preset.id,
                position: position as i64,
                name: &preset.name,
                codec,
                bit_depth,
                bitrate_kbps,
            })?;
        }
    }
    if edited.filename_pattern != stored.filename_pattern {
        write_pattern(sql, &edited.filename_pattern)?;
        let (error, character) = pattern_verdict(&edited.filename_pattern);
        sql.run(&SetFilenamePatternVerdictParams { error, character: character.as_deref() })?;
    }
    if edited.folder_pattern != stored.folder_pattern {
        write_pattern(sql, &edited.folder_pattern)?;
        let (error, character) = pattern_verdict(&edited.folder_pattern);
        sql.run(&SetFolderPatternVerdictParams { error, character: character.as_deref() })?;
    }
    if edited.last_save_preset.id != stored.last_save_preset.id {
        sql.run(&SetLastSavePresetParams { id: &edited.last_save_preset.id })?;
    }
    Ok(())
}

/// A value a name pattern holds, with the writes of the table its pattern's
/// pieces are rows of.
trait PatternValue: Copy {
    /// Delete every piece of the stored pattern.
    fn delete_pieces(sql: &WriteContext<'_>) -> rusqlite::Result<()>;
    /// Store one piece, a value or a text, at `position`.
    fn insert_piece(
        sql: &WriteContext<'_>,
        position: i64,
        value: Option<&'static str>,
        text: Option<&str>,
    ) -> rusqlite::Result<()>;
    fn from_column(column: &str) -> Option<Self>;
    fn column(self) -> &'static str;
}

impl PatternValue for SaveFilenameValue {
    fn delete_pieces(sql: &WriteContext<'_>) -> rusqlite::Result<()> {
        sql.run(&DeleteFilenameTokensParams {})?;
        Ok(())
    }

    fn insert_piece(
        sql: &WriteContext<'_>,
        position: i64,
        value: Option<&'static str>,
        text: Option<&str>,
    ) -> rusqlite::Result<()> {
        sql.run(&InsertFilenameTokenParams { position, value, text })?;
        Ok(())
    }

    fn from_column(column: &str) -> Option<Self> {
        Some(match column {
            "title" => Self::Title,
            "artist" => Self::Artist,
            "album" => Self::Album,
            "album_year" => Self::AlbumYear,
            "release_year" => Self::ReleaseYear,
            "track_number" => Self::TrackNumber,
            "disc_number" => Self::DiscNumber,
            "track_total" => Self::TrackTotal,
            _ => return None,
        })
    }

    fn column(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Artist => "artist",
            Self::Album => "album",
            Self::AlbumYear => "album_year",
            Self::ReleaseYear => "release_year",
            Self::TrackNumber => "track_number",
            Self::DiscNumber => "disc_number",
            Self::TrackTotal => "track_total",
        }
    }
}

impl PatternValue for SaveFolderValue {
    fn delete_pieces(sql: &WriteContext<'_>) -> rusqlite::Result<()> {
        sql.run(&DeleteFolderTokensParams {})?;
        Ok(())
    }

    fn insert_piece(
        sql: &WriteContext<'_>,
        position: i64,
        value: Option<&'static str>,
        text: Option<&str>,
    ) -> rusqlite::Result<()> {
        sql.run(&InsertFolderTokenParams { position, value, text })?;
        Ok(())
    }

    fn from_column(column: &str) -> Option<Self> {
        Some(match column {
            "artist" => Self::Artist,
            "album" => Self::Album,
            "album_year" => Self::AlbumYear,
            "release_year" => Self::ReleaseYear,
            "label" => Self::Label,
            "catalog_number" => Self::CatalogNumber,
            _ => return None,
        })
    }

    fn column(self) -> &'static str {
        match self {
            Self::Artist => "artist",
            Self::Album => "album",
            Self::AlbumYear => "album_year",
            Self::ReleaseYear => "release_year",
            Self::Label => "label",
            Self::CatalogNumber => "catalog_number",
        }
    }
}

/// The pattern whose stored pieces, in order, are `tokens`, rows of
/// `Value`'s table.
fn pattern_of<Value: PatternValue>(
    tokens: Vec<NameTokenColumns>,
) -> Result<NamePattern<Value>, DbError> {
    let pieces = tokens
        .into_iter()
        .map(|token| match (token.value, token.text) {
            (Some(value), None) => Value::from_column(&value)
                .map(NamePiece::Value)
                .ok_or_else(|| invalid("value", value)),
            (None, Some(text)) => Ok(NamePiece::Text(text)),
            (value, text) => Err(invalid("value", (value, text))),
        })
        .collect::<Result<_, _>>()?;
    Ok(NamePattern::new(pieces))
}

/// The verdict stored with `pattern`'s pieces: why it can't make a name, when
/// it can't.
fn pattern_verdict<Value>(pattern: &NamePattern<Value>) -> (Option<&'static str>, Option<String>) {
    match pattern.validate() {
        Ok(()) => (None, None),
        Err(error) => {
            let (kind, character) = error.stored();
            (Some(kind), character)
        }
    }
}

/// Replace the stored pattern of `Value`'s table with `pattern`, piece by
/// piece.
fn write_pattern<Value: PatternValue>(
    sql: &WriteContext<'_>,
    pattern: &NamePattern<Value>,
) -> rusqlite::Result<()> {
    Value::delete_pieces(sql)?;
    for (position, piece) in pattern.pieces().iter().enumerate() {
        let (value, text) = match piece {
            NamePiece::Value(value) => (Some(value.column()), None),
            NamePiece::Text(text) => (None, Some(text.as_str())),
        };
        Value::insert_piece(sql, position as i64, value, text)?;
    }
    Ok(())
}

/// A stored value the schema's checks should have refused.
fn invalid(column: &str, value: impl std::fmt::Debug) -> DbError {
    DbError::unreadable(format!("the preferences' {column}"), value)
}

/// A column's value that the schema's checks should have refused.
fn invalid_column(value: impl std::fmt::Debug) -> FromSqlError {
    FromSqlError::Other(format!("preferences hold {value:?}").into())
}

impl FromSql for DiscogsValidation {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_str()? {
            "unvalidated" => Ok(Self::Unvalidated),
            "valid" => Ok(Self::Valid),
            "rejected" => Ok(Self::Rejected),
            other => Err(invalid_column(other)),
        }
    }
}

impl FromSql for ReplayGainMode {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_str()? {
            "off" => Ok(Self::Off),
            "track" => Ok(Self::Track),
            "album" => Ok(Self::Album),
            other => Err(invalid_column(other)),
        }
    }
}

/// A stored countdown is its seconds; the column holds NULL for
/// [`SidePauseCountdown::Off`].
impl FromSql for SidePauseCountdown {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_i64()? {
            5 => Ok(Self::Seconds5),
            15 => Ok(Self::Seconds15),
            30 => Ok(Self::Seconds30),
            45 => Ok(Self::Seconds45),
            60 => Ok(Self::Seconds60),
            other => Err(invalid_column(other)),
        }
    }
}

impl FromSql for ImportDestination {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_str()? {
            "this_device" => Ok(Self::ThisDevice),
            "cloud" => Ok(Self::Cloud),
            other => Err(invalid_column(other)),
        }
    }
}

impl FromSql for AlbumHeadDetail {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_str()? {
            "less" => Ok(Self::Less),
            "more" => Ok(Self::More),
            other => Err(invalid_column(other)),
        }
    }
}

impl FromSql for CastTranscodeFormat {
    fn column_result(column: ValueRef<'_>) -> FromSqlResult<Self> {
        match column.as_str()? {
            "mp3" => Ok(Self::Mp3),
            "wav" => Ok(Self::Wav),
            other => Err(invalid_column(other)),
        }
    }
}

/// Plant damage for a test: the `preferences` row of the library stored
/// under `directory` names a replay gain mode no build knows. The column's
/// CHECK refuses that value, so no write stores it; a damaged file could
/// hold it, and the read checks for it.
#[cfg(any(test, feature = "test-utils"))]
pub fn plant_unknown_replay_gain_mode_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "preferences",
        "PRAGMA ignore_check_constraints = 1; \
         UPDATE preferences SET replay_gain_mode = 'unknown';",
    );
}

/// Plant damage for a test: every write of the `preferences` row of the
/// library stored under `directory` fails, as a full disk fails it.
#[cfg(any(test, feature = "test-utils"))]
pub fn fail_preferences_writes_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "preferences",
        "CREATE TRIGGER fail_preferences_write BEFORE UPDATE ON preferences \
         BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;",
    );
}

#[cfg(test)]
#[path = "row_tests.rs"]
mod tests;
