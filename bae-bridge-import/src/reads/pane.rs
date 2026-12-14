//! One candidate as the apps' import pane reads it: its head, and one live
//! query for each thing the pane shows of its draft, each set to the key of the
//! candidate the pane shows.

use bae_import::tables::import_list::mapping_rows;
use bae_import::tables::import_list::pane::{album_artists_of, filed_album_of, summary_of};
use bae_import::{
    ArtistField, CandidateDraftSummary, CandidateKey, DraftAlbum, ImportCandidateHead, ImportError,
    LeftOutAudio, MappingFileRow, MappingImage, TrackTableSide,
};
use bae_store::Store;

/// A live read of one part of the pane, set to the candidate the request names.
pub(crate) type PaneRead<Part> =
    coven::ReconfigurableLiveQuery<Option<CandidateKey>, Option<Part>, ImportError>;

coven::read!(
    ShownPaneHead(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT head.*
    FROM @bae_import::tables::import_list::pane_read::PaneHeadRows(
        keys: (SELECT :key AS candidate_key)) AS head
"#
);

coven::read!(
    ShownPaneSummary(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT summary.*
    FROM @bae_import::tables::import_list::pane_read::PaneSummaryRows(
        keys: (SELECT :key AS candidate_key)) AS summary
"#
);

coven::read!(
    ShownPaneAlbumArtists(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT artist.*
    FROM @bae_import::tables::import_list::pane_read::DraftAlbumArtists(
        keys: (SELECT :key AS candidate_key)) AS artist
"#
);

coven::read!(
    ShownPaneTracks(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT track.*
    FROM @bae_import::tables::import_list::pane_read::DraftSidedTracks(
        keys: (SELECT :key AS candidate_key)) AS track
    ORDER BY track.row_position
"#
);

coven::read!(
    ShownPaneFiles(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT free.*
    FROM @bae_import::tables::import_list::pane_read::DraftUnplayedFiles(
        keys: (SELECT :key AS candidate_key)) AS free
    ORDER BY free.unplayed_position
"#
);

coven::read!(
    ShownPaneImages(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT image.*
    FROM @bae_import::tables::import_list::pane_read::ListedCandidateImages(
        keys: (SELECT :key AS candidate_key)) AS image
    ORDER BY image.position
"#
);

coven::read!(
    ShownPaneFiledAlbum(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT album.*
    FROM @bae_import::tables::import_list::pane_read::DraftLibraryAlbum(
        keys: (SELECT :key AS candidate_key)) AS album
"#
);

coven::read!(
    ShownPaneLeftOut(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT unread.*
    FROM @bae_import::tables::import_list::pane_read::DraftLeftOutFiles(
        keys: (SELECT :key AS candidate_key)) AS unread
    ORDER BY unread.position
"#
);

/// Where the candidate stands; `None` for no key or a key naming no release
/// the list lists, which clears a selection.
pub(crate) fn subscribe_head(store: &Store) -> PaneRead<ImportCandidateHead> {
    follow(
        store,
        |key| ShownPaneHeadParams { key },
        |rows| {
            bae_store::at_most_one::<ShownPaneHeadParams, _>(rows)?
                .map(|row| row.head)
                .map(ImportCandidateHead::of)
                .transpose()
        },
    )
}

/// The summary of the candidate's draft; `None` for no key, a key naming no
/// release the list lists, or a release this device imported.
pub(crate) fn subscribe_summary(store: &Store) -> PaneRead<CandidateDraftSummary> {
    follow(
        store,
        |key| ShownPaneSummaryParams { key },
        |rows| {
            summary_of(
                bae_store::at_most_one::<ShownPaneSummaryParams, _>(rows)?.map(|row| row.summary),
            )
        },
    )
}

/// The draft's album artists, each with how it stands to the library; `None`
/// when the draft names none or the candidate holds no draft.
pub(crate) fn subscribe_album_artists(store: &Store) -> PaneRead<ArtistField> {
    follow(
        store,
        |key| ShownPaneAlbumArtistsParams { key },
        |rows| {
            album_artists_of(
                bae_store::at_most_one::<ShownPaneAlbumArtistsParams, _>(rows)?
                    .map(|row| row.artist),
            )
        },
    )
}

/// The draft's tracks on the track table's sides and runs, each marked by
/// whether the preview player plays it; `None` when the draft has no track or
/// the candidate holds no draft.
pub(crate) fn subscribe_tracks(store: &Store) -> PaneRead<Vec<TrackTableSide>> {
    follow(
        store,
        |key| ShownPaneTracksParams { key },
        |rows| mapping_rows::track_sides_of(rows.into_iter().map(|row| row.track).collect()),
    )
}

/// The files of the candidate's folder that no track of its draft plays from;
/// `None` when there are none or the candidate holds no draft.
pub(crate) fn subscribe_files(store: &Store) -> PaneRead<Vec<MappingFileRow>> {
    follow(
        store,
        |key| ShownPaneFilesParams { key },
        |rows| mapping_rows::files_of(rows.into_iter().map(|row| row.free).collect()),
    )
}

/// The images of the candidate's folder, for a draft and for a release this
/// device imported; `None` when it has none.
pub(crate) fn subscribe_images(store: &Store) -> PaneRead<Vec<MappingImage>> {
    follow(
        store,
        |key| ShownPaneImagesParams { key },
        |rows| mapping_rows::images_of(rows.into_iter().map(|row| row.image).collect()),
    )
}

/// The album an import of the candidate's draft files under; `None` for a
/// candidate that holds no draft.
pub(crate) fn subscribe_filed_album(store: &Store) -> PaneRead<DraftAlbum> {
    follow(
        store,
        |key| ShownPaneFiledAlbumParams { key },
        |rows| {
            filed_album_of(
                bae_store::at_most_one::<ShownPaneFiledAlbumParams, _>(rows)?.map(|row| row.album),
            )
        },
    )
}

/// The audio an import of the candidate's draft leaves out; `None` where it
/// takes all the folder's audio or the candidate holds no draft.
pub(crate) fn subscribe_left_out(store: &Store) -> PaneRead<LeftOutAudio> {
    follow(
        store,
        |key| ShownPaneLeftOutParams { key },
        |rows| mapping_rows::left_out_of(rows.into_iter().map(|row| row.unread).collect()),
    )
}

/// A live read, set to no key, that runs the statement `params` makes of the
/// key it is set to and shows what `part` makes of its rows.
fn follow<Q, Part>(
    store: &Store,
    params: fn(Option<CandidateKey>) -> Q,
    part: fn(Q::Rows) -> Result<Option<Part>, ImportError>,
) -> PaneRead<Part>
where
    Q: coven::LiveReads,
    Part: Clone + PartialEq + Send + 'static,
{
    store
        .subscribe_reconfigurable(None, move |key: &Option<CandidateKey>| Ok(params(key.clone())))
        .process(move |_, rows| part(rows))
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
