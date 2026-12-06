use super::*;

mod candidates;
mod identify;
mod signals;

pub(crate) use candidates::*;
pub(crate) use identify::*;

/// A candidate's key as automation names it: the hex of its bytes, so a
/// folder whose name isn't valid Unicode is named as surely as any other.
pub(crate) fn candidate_key_name(key: &CandidateKey) -> String {
    hex::encode(key.as_bytes())
}

/// The key a caller names, refused when the name is not the hex of a key's
/// bytes.
pub(crate) fn candidate_key_named(name: &str) -> Result<CandidateKey, AutomationError> {
    hex::decode(name).map(CandidateKey::from).map_err(|error| {
        AutomationError::validation(format!(
            "candidate key '{name}' is not the hex of a key's bytes: {error}"
        ))
    })
}

/// A watched folder's key: the hex of its path's bytes, which names a folder
/// whose name isn't UTF-8 as its shown text cannot.
pub(crate) fn watched_folder_key(path: &Path) -> String {
    hex::encode(coven::path_bytes(path))
}

pub(crate) fn watched_folder_named(key: &str) -> Result<PathBuf, AutomationError> {
    let bytes = hex::decode(key).map_err(|error| {
        AutomationError::validation(format!(
            "watched folder key '{key}' is not the hex of a path's bytes: {error}"
        ))
    })?;
    coven::path_from_bytes(bytes).map_err(|error| {
        AutomationError::validation(format!(
            "watched folder key '{key}' names no path on this device: {error}"
        ))
    })
}

pub(super) fn expect_no_args(args: Value, tool_name: &str) -> Result<(), AutomationError> {
    match args {
        Value::Null => Ok(()),
        Value::Object(map) if map.is_empty() => Ok(()),
        other => Err(AutomationError::validation(format!(
            "tool '{tool_name}' does not accept arguments, got {other}"
        ))),
    }
}

pub(super) fn from_value<T: for<'de> Deserialize<'de>>(value: Value) -> Result<T, AutomationError> {
    serde_json::from_value(value).map_err(|e| AutomationError::validation(e.to_string()))
}

pub(super) fn to_value<T: Serialize>(value: T) -> Result<Value, AutomationError> {
    serde_json::to_value(value).map_err(|e| AutomationError::internal(e.to_string()))
}

/// Wrap a list result under a named key: MCP `structuredContent` must be an
/// object.
pub(super) fn to_list_value<T: Serialize>(
    key: &str,
    values: Vec<T>,
) -> Result<Value, AutomationError> {
    let mut map = Map::new();
    map.insert(key.to_string(), to_value(values)?);
    Ok(Value::Object(map))
}

pub(super) fn schema_object<T: JsonSchema>() -> Map<String, Value> {
    let value = serde_json::to_value(schemars::schema_for!(T)).expect("serialize JSON schema");
    let mut map = match value {
        Value::Object(map) => map,
        _ => unreachable!("JSON schema is an object"),
    };
    // MCP requires a root `type: "object"`, which tagged-enum schemas omit.
    map.entry("type".to_string()).or_insert_with(|| Value::String("object".to_string()));
    map
}

pub(super) fn empty_input_schema() -> Map<String, Value> {
    let mut schema = Map::new();
    schema.insert("type".to_string(), Value::String("object".to_string()));
    schema.insert("properties".to_string(), Value::Object(Map::new()));
    schema
}

pub(super) fn automation_output_snapshot(
    snapshot: bae_transfers::OutputSnapshot,
) -> AutomationOutputSnapshot {
    use bae_transfers::{OutputKind, OutputState};
    let outputs = snapshot
        .rows
        .into_iter()
        .map(|row| {
            let op = row.op;
            let state = match op.state {
                OutputState::Queued => AutomationOutputState::Queued,
                OutputState::Active { progress } => {
                    AutomationOutputState::Active { percent: progress }
                }
                OutputState::Failed { error } => AutomationOutputState::Failed { error },
            };
            let kind = match op.payload.kind {
                OutputKind::Export => AutomationOutputKind::Export,
                OutputKind::Save { preset, .. } => {
                    AutomationOutputKind::Save { preset_name: preset.name }
                }
            };
            AutomationOutputOp {
                release_id: op.release_id,
                target_dir: op.payload.target_dir.to_string_lossy().to_string(),
                file_count: op.file_count,
                total_size: op.total_size,
                release: row
                    .release
                    .map(|release| AutomationQueuedRelease { title: release.title }),
                created_at: op.created_at,
                state,
                kind,
            }
        })
        .collect();
    AutomationOutputSnapshot {
        outputs,
        total: AutomationOutputProgress {
            queued: snapshot.total.queued,
            active: snapshot.total.active,
            failed: snapshot.total.failed,
        },
        paused: snapshot.paused,
    }
}

/// Refuse a transition core does not offer for the release, naming the ones it
/// does.
pub(super) fn require_action(
    summary: &AutomationReleaseSummary,
    action: AutomationReleaseStorageAction,
    requested: &str,
) -> Result<(), AutomationError> {
    if summary.storage_actions.contains(&action) {
        return Ok(());
    }
    let available = summary.storage_actions.iter().map(storage_action_name).collect::<Vec<_>>();
    let available = if available.is_empty() {
        "none (this library has no storage)".to_string()
    } else {
        available.join(", ")
    };
    Err(AutomationError::validation(format!(
        "release '{}' cannot {requested} right now; available: {available}",
        summary.id
    )))
}

/// The request name a caller uses for a transition.
fn storage_action_name(action: &AutomationReleaseStorageAction) -> &'static str {
    action.into_core().key()
}

mirror_enum! {
    AutomationReleaseStorageAction = ReleaseStorageAction,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Upload, Pin, Unpin, MoveToThisDevice },
}

/// Split a single-source request into the query and the source to ask.
pub(super) fn search_query(query: AutomationSearchQuery) -> (SearchQuery, LookupCatalog) {
    match query {
        AutomationSearchQuery::General { artist, album, source } => {
            (SearchQuery::General { artist, album }, source.into_core())
        }
        AutomationSearchQuery::CatalogNumber { catalog_number, source } => {
            (SearchQuery::CatalogNumber { catalog_number }, source.into_core())
        }
        AutomationSearchQuery::Barcode { barcode, source } => {
            (SearchQuery::Barcode { barcode }, source.into_core())
        }
    }
}

mirror_enum! {
    AutomationLookupCatalog = LookupCatalog,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { MusicBrainz, Discogs },
}

impl AutomationMetadataRef {
    pub(crate) fn from_core(reference: MetadataRef) -> Self {
        Self { catalog: reference.catalog().into(), key: reference.key().to_string() }
    }
}

impl AutomationLookupRef {
    pub(crate) fn from_core(reference: bae_catalogs::records::LookupRef) -> Self {
        Self {
            catalog: AutomationLookupCatalog::from_core(reference.catalog()),
            key: reference.key().to_string(),
        }
    }

    pub(crate) fn into_core(self) -> bae_catalogs::records::LookupRef {
        bae_catalogs::records::LookupRef::new(self.catalog.into_core(), self.key)
    }
}

impl AutomationReleaseRecord {
    /// Adds core's page URL beside the catalog identity.
    pub(crate) fn from_core(record: bae_catalogs::records::ReleaseRecord) -> Self {
        let url = record.page().to_string();
        match record {
            bae_catalogs::records::ReleaseRecord::Pressing { release, album } => Self::Pressing {
                release: AutomationMetadataRef::from_core(release),
                album_key: album.map(|album| album.key().to_string()),
                url,
            },
            bae_catalogs::records::ReleaseRecord::Album { album } => {
                Self::Album { album: AutomationMetadataRef::from_core(album), url }
            }
        }
    }
}

impl AutomationPressingLink {
    pub(crate) fn from_core(link: PressingLink) -> Self {
        Self {
            record: AutomationLookupRef::from_core(link.record),
            partners: link.partners.into_iter().map(AutomationLookupRef::from_core).collect(),
        }
    }

    pub(crate) fn into_core(self) -> PressingLink {
        PressingLink {
            record: self.record.into_core(),
            partners: self.partners.into_iter().map(AutomationLookupRef::into_core).collect(),
        }
    }
}

mirror_enum! {
    AutomationCandidateEditField = CandidateEditField,
    into_core: pub(crate) fn,
    variants: {
        AlbumTitle,
        AlbumYear,
        PressingYear,
    },
}

/// A label row as an agent types it: a name and a number. The core gives the
/// row back the ids of the row it was, while it keeps that row's name.
impl AutomationLabelRow {
    pub(crate) fn into_core(self) -> bae_import::RawLabelEdit {
        bae_import::RawLabelEdit {
            name: self.name,
            catalog_number: self.catalog_number,
            ..Default::default()
        }
    }
}

mirror_enum! {
    AutomationEvidenceSignal = bae_import::EvidenceSignal,
    from_core: pub(crate) fn,
    variants: { Barcode, DiscId },
}

mirror_struct! {
    AutomationFileEvidence = bae_import::FileEvidence,
    from_core: pub(crate) fn,
    fields: {
        signal: (AutomationEvidenceSignal),
        value,
        file_id,
    },
}

mirror_struct! {
    AutomationSearchResults = GroupedSearchResults,
    from_core: pub(crate) fn,
    fields: {
        groups: (each AutomationReleaseGroup),
        statuses: (each AutomationLibraryStatus),
    },
}

mirror_struct! {
    AutomationReleaseGroupSource = bae_identify::release_group::ReleaseGroupSource,
    from_core: pub(crate) fn,
    fields: { source: (into), group_url: (opt into), album_links_unread },
}

impl AutomationPressing {
    /// `pick` is derived by core from the row's releases, not stored.
    pub(crate) fn from_core(pressing: bae_identify::release_group::Pressing) -> Self {
        Self {
            pick: AutomationPressingLink::from_core(pressing.pick()),
            releases: pressing
                .releases
                .into_iter()
                .map(AutomationMetadataResult::from_core)
                .collect(),
        }
    }
}

impl AutomationReleaseGroup {
    /// The automation surface has no viewer language: its artist is the
    /// credit line's names joined in English.
    pub(crate) fn from_core(group: ReleaseGroup) -> Self {
        Self {
            id: group.id,
            titles: group.titles,
            artists: group.artists.iter().map(|line| line.plain_text()).collect(),
            labels: group.labels,
            cover_art: group.cover_art.map(AutomationRemoteCover::from_core),
            sources: group
                .sources
                .into_iter()
                .map(AutomationReleaseGroupSource::from_core)
                .collect(),
            year_min: group.year_min,
            year_max: group.year_max,
            sections: group
                .sections
                .into_iter()
                .map(AutomationPressingSection::from_core)
                .collect(),
        }
    }
}

mirror_struct! {
    AutomationPressingSection = bae_identify::release_group::PressingSection,
    from_core: pub(crate) fn,
    fields: {
        album: (opt AutomationAlbumHeading),
        pressings: (each AutomationPressing),
        narrowed_out: (each AutomationPressing),
    },
}

mirror_struct! {
    AutomationAlbumHeading = bae_identify::release_group::AlbumHeading,
    from_core: pub(crate) fn,
    fields: { title, source: (AutomationReleaseGroupSource) },
}

impl AutomationMetadataResult {
    /// Keeps what an MCP client reads; the rest is core's pairing and ranking
    /// evidence.
    pub(crate) fn from_core(result: MetadataResult) -> Self {
        let facts = result.facts();
        Self {
            source: AutomationLookupCatalog::from_core(result.source),
            release_id: result.release_id,
            title: result.title,
            artist: result.artist.map(|line| line.plain_text()),
            year: result.year,
            labels: result.labels,
            facts,
            barcodes: result.barcodes,
            cover_art: result.cover_art.map(AutomationRemoteCover::from_core),
            source_group_id: result.source_group_id,
        }
    }
}

mirror_struct! {
    AutomationLibraryStatus = LibraryStatus,
    from_core: pub(crate) fn,
    fields: {
        release_id,
        albums: (each AutomationLibraryAlbumMatch),
    },
}

mirror_struct! {
    AutomationLibraryAlbumMatch = bae_records::LibraryAlbumMatch,
    from_core: pub(crate) fn,
    fields: { album_id, album_title, holds_release },
}

mirror_struct! {
    AutomationRemoteCover = RemoteCover,
    from_core: pub(crate) fn,
    fields: {
        image: (AutomationRemoteImageSet),
        label: (AutomationCoverLabel),
        source: (into),
        standing: (AutomationCoverStanding),
    },
}

mirror_enum! {
    AutomationCoverLabel = bae_catalogs::remote_image::CoverLabel,
    from_core: pub(crate) fn,
    variants: {
        Lead { release_group },
        Gallery { types: (each AutomationCoverImageType), comment },
    },
}

mirror_enum! {
    AutomationCoverImageType = bae_catalogs::remote_image::CoverImageType,
    from_core: pub(crate) fn,
    variants: {
        Front, Back, Booklet, Medium, Obi, Spine, Track, Liner, Sticker, Poster, Watermark, Raw,
        Matrix, Top, Bottom, Tray, Other,
    },
}

mirror_enum! {
    AutomationGalleryLabel = bae_views::album_detail::GalleryLabel,
    from_core: pub(crate) fn,
    variants: { Cover, File { name } },
}

mirror_enum! {
    AutomationCoverStanding = bae_catalogs::remote_image::CoverStanding,
    from_core: pub(crate) fn,
    variants: { Stated, Unstated },
}

mirror_struct! {
    AutomationRemoteImageSet = bae_catalogs::remote_image::RemoteImageSet,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { url, downscaled: (each AutomationDownscaledCopy) },
}

mirror_struct! {
    AutomationDownscaledCopy = bae_catalogs::remote_image::DownscaledCopy,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { url, max_edge },
}

mirror_struct! {
    AutomationTypedPressing = bae_types::pressing::TypedPressing,
    into_core: pub(crate) fn,
    fields: { year, labels, barcodes },
}

impl AutomationCandidateEdit {
    pub(crate) fn from_core(form: bae_import::RawReleaseEdit) -> Self {
        let error = form.shape().err().map(|error| error.to_string());
        let bae_import::RawReleaseEdit {
            album_title,
            album_person_assignments,
            album_year,
            pressing,
            tracks,
        } = form;
        Self {
            album_title,
            album_person_assignments: album_person_assignments
                .into_iter()
                .map(AutomationCredited::from_core)
                .collect(),
            album_year,
            pressing,
            tracks: tracks.into_iter().map(AutomationTrackUserEdit::from_form_row).collect(),
            error,
        }
    }
}

impl AutomationReleaseMetadataEdit {
    pub(crate) fn into_core(self) -> bae_import::ReleaseMetadataEdit {
        bae_import::ReleaseMetadataEdit {
            album_title: self.album_title,
            album_person_assignments: self
                .album_person_assignments
                .into_iter()
                .map(AutomationCredited::into_core)
                .collect(),
            album_year: self.album_year,
            pressing: self.pressing.into_core(),
            tracks: self.tracks.into_iter().map(AutomationTrackUserEdit::into_core).collect(),
        }
    }
}

impl AutomationTrackUserEdit {
    /// Drops the form row's id and audio, which automation neither reads nor
    /// sets.
    pub(crate) fn from_form_row(track: bae_import::RawTrackEdit) -> Self {
        Self {
            title: track.title,
            person_assignments: AutomationTrackPersonAssignments::from_core(
                track.person_assignments,
            ),
        }
    }

    pub(crate) fn into_core(self) -> TrackUserEdit {
        TrackUserEdit {
            title: self.title,
            person_assignments: self.person_assignments.into_core(),
            // Automation never sets which audio backs a track.
            file: None,
        }
    }
}

mirror_struct! {
    AutomationExistingPerson = bae_records::ExistingPerson,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: {
        person_id,
        name,
        sort_name,
        musicbrainz_artist_id,
        discogs_artist_id,
    },
}

mirror_struct! {
    AutomationArtistCredit = bae_catalogs::credits::ArtistCredit,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { name, sort_name, musicbrainz_artist_id, discogs_artist_id, credited_as },
}

mirror_struct! {
    AutomationCreditName = bae_records::credits::CreditName,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { key, name },
}

mirror_enum! {
    AutomationPersonAssignment = bae_import::PersonAssignment,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: {
        Picked { artist: (AutomationExistingPerson), credit_name: (opt AutomationCreditName) },
        Credit { credit: (AutomationArtistCredit) },
    },
}

mirror_struct! {
    AutomationCredited = bae_import::Credited,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { artist: (AutomationPersonAssignment), join },
}

mirror_enum! {
    AutomationTrackPersonAssignments = bae_import::TrackPersonAssignments,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: {
        AlbumPeople,
        Explicit(assignments: (each AutomationCredited)),
    },
}

/// Fills core's unnamed `Remote` payloads from the named fields.
pub(super) fn cover_selection(selection: AutomationCoverSelection) -> CoverSelection {
    match selection {
        AutomationCoverSelection::Remote { image, source } => {
            CoverSelection::Remote(image.into_core(), source.into())
        }
        AutomationCoverSelection::Local { path } => CoverSelection::Local(path),
    }
}

mirror_enum! {
    AutomationPrepareStep = PrepareStep,
    from_core: pub(crate) fn,
    variants: { Queued, ValidatingSourceFiles, LookingUpPeople },
}

mirror_enum! {
    AutomationImportPhase = ImportPhase,
    from_core: pub(crate) fn,
    variants: { ReadingFiles, MeasuringLoudness, Finalizing },
}

impl AutomationRelease {
    /// Drops core's `source_audio`, which the candidate view reports.
    pub(crate) fn from_core(
        release: ReleaseDetail,
        track_groups: Vec<bae_views::album_detail::TrackGroup>,
    ) -> Self {
        let tracks: Vec<AutomationTrackDetail> = track_groups
            .iter()
            .flat_map(|group| group.tracks.iter().cloned())
            .map(AutomationTrackDetail::from_core)
            .collect();
        Self {
            summary: AutomationReleaseSummary::from_core(release.summary),
            name: AutomationReleaseName::from_core(release.name),
            year: release.year,
            labels: release.labels,
            facts: release.facts,
            total_duration_ms: release.total_duration_ms,
            tracks,
            track_groups: track_groups.into_iter().map(AutomationTrackGroup::from_core).collect(),
            files: release.files.into_iter().map(AutomationFileDetail::from_core).collect(),
            image_files: release
                .image_files
                .into_iter()
                .map(AutomationFileDetail::from_core)
                .collect(),
            gallery_items: release
                .gallery_items
                .into_iter()
                .map(AutomationGalleryItem::from_core)
                .collect(),
            records: release.records.into_iter().map(AutomationReleaseRecord::from_core).collect(),
        }
    }
}

impl AutomationTrackGroup {
    /// Drops core's display-only `total_duration_ms` and `shows_time`.
    pub(crate) fn from_core(group: bae_views::album_detail::TrackGroup) -> Self {
        Self {
            side: AutomationTrackSide::from_core(group.side),
            tracks: group.tracks.into_iter().map(AutomationTrackDetail::from_core).collect(),
        }
    }
}

mirror_struct! {
    AutomationReleaseSummary = bae_views::album_detail::ReleaseSummary,
    from_core: pub(crate) fn,
    fields: {
        id,
        album_id,
        media,
        storage_state: (into),
        storage_actions: (each AutomationReleaseStorageAction),
        upload: (opt AutomationReleaseUpload),
        transitioning,
        file_count,
        total_size,
        cover: (opt AutomationImageRef),
    },
}

impl AutomationReleaseUpload {
    /// Drops core's bytes, which an automation client polls the release for
    /// rather than follows.
    pub(crate) fn from_core(upload: bae_views::album_detail::ReleaseUpload) -> Self {
        Self { queued: upload.progress.queued, uploading: upload.progress.uploading }
    }
}

impl AutomationImageRef {
    /// Drops core's `image_type`, which the automation fetch does not take.
    pub(crate) fn from_core(image: ImageRef) -> Self {
        Self { id: image.id, version: image.version }
    }
}

impl AutomationTrackDetail {
    /// Drops core's `display_artist`, a rendering choice.
    pub(crate) fn from_core(track: TrackDetail) -> Self {
        Self {
            id: track.id,
            title: track.title,
            duration_ms: track.duration_ms,
            person_names: track.artist_line.plain_text(),
            position_text: track.position_text,
            position: AutomationTrackPosition::from_core(track.position),
        }
    }
}

mirror_enum! {
    AutomationTrackPosition = TrackPosition,
    from_core: pub(crate) fn,
    variants: {
        Sided { side_letter, number },
        Disc { disc, number },
        Flat { number },
    },
}

mirror_enum! {
    AutomationTrackSide = TrackSide,
    from_core: pub(crate) fn,
    variants: {
        Sided { side_letter },
        Disc { disc },
        Flat,
    },
}

impl AutomationFileDetail {
    /// Lifts the audio format out of core's nested scan record.
    pub(crate) fn from_core(file: FileDetail) -> Self {
        Self {
            id: file.id,
            original_filename: file.original_filename,
            file_size: file.file_size,
            is_image: file.is_image,
            content_type: file.content_type,
            audio_format: file
                .source_audio
                .map(|source_audio| AutomationAudioFormat::from_core(source_audio.format)),
        }
    }
}

mirror_struct! {
    AutomationAudioFormat = AudioFormat,
    from_core: pub(crate) fn,
    fields: {
        codec,
        sample_rate_hz,
        bits_per_sample,
        bitrate_kbps,
        channels,
    },
}

mirror_enum! {
    AutomationGallerySource = GallerySource,
    from_core: pub(crate) fn,
    variants: {
        Cover(image: (AutomationImageRef)),
        ReleaseFile { file_id },
        EmbeddedPicture { picture_id },
    },
}

mirror_struct! {
    AutomationGalleryItem = GalleryItem,
    from_core: pub(crate) fn,
    fields: { id, label: (AutomationGalleryLabel), source: (AutomationGallerySource) },
}

impl AutomationLibrarySearchResults {
    /// Keeps albums and tracks; automation does not expose the other hits.
    pub(crate) fn from_core(results: SearchResults) -> Self {
        Self {
            albums: results
                .albums
                .into_iter()
                .map(AutomationAlbumSearchResult::from_core)
                .collect(),
            tracks: results
                .tracks
                .into_iter()
                .map(AutomationTrackSearchResult::from_core)
                .collect(),
        }
    }
}

impl AutomationAlbumSearchResult {
    /// The automation surface has no viewer language: its artist is the
    /// line's plain text.
    pub(crate) fn from_core(album: bae_views::album_detail::AlbumSearchResult) -> Self {
        Self {
            id: album.id,
            title: album.title,
            year: album.year,
            person_name: album.artist_line.plain_text(),
            cover: album.cover.map(AutomationImageRef::from_core),
        }
    }
}

impl AutomationTrackSearchResult {
    /// Drops the cover, which the album hit already carries.
    pub(crate) fn from_core(track: bae_views::album_detail::ListedTrack) -> Self {
        Self {
            id: track.track_id,
            title: track.display.title,
            duration_ms: track.duration_ms,
            album_id: track.display.album_id,
            album_title: track.display.album_title,
            person_name: track.display.artist_line.plain_text(),
        }
    }
}

#[cfg(test)]
#[path = "convert_tests.rs"]
mod tests;
