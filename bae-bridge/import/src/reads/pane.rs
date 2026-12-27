//! One candidate as the apps' import pane reads it: its head, and one live
//! query for each thing the pane shows of its draft, each set to the key of the
//! candidate the pane shows. The summary, the track table, the files and the
//! images run the statements bae-import's operations run; the other four are
//! stated here.

use crate::types::BridgeSheetLineId;
use bae_import::folder_scanner::SheetBindingOption;
use bae_import::import_list::mapping_rows;
use bae_import::import_list::pane::{album_artists_of, filed_album_of, summary_of};
use bae_import::import_list::pane_read::{
    PaneImagesParams, PaneSummaryParams, PaneTracksParams, PaneUnplayedFilesParams,
};
use bae_import::{
    ArtistField, CandidateDraftSummary, CandidateKey, DraftAlbum, ImportCandidateHead, ImportError,
    LeftOutAudio, MappingFileRow, MappingImage, TrackTableSide,
};
use bae_store::Store;

/// A live read of one part of the pane, set to what the request names: the
/// candidate, or one thing of it.
pub(crate) type PaneRead<Part, Id = CandidateKey> =
    coven::ReconfigurableLiveQuery<Option<Id>, Option<Part>, ImportError>;

coven::read!(
    ShownPaneHead(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT head.*
    FROM @bae_import_list::pane_read::PaneHeadRows(
        keys: (SELECT :key AS candidate_key)) AS head
"#
);

coven::read!(
    ShownPaneAlbumArtists(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT artist.*
    FROM @bae_import_list::pane_read::DraftAlbumArtists(
        keys: (SELECT :key AS candidate_key)) AS artist
"#
);

coven::read!(
    ShownPaneFiledAlbum(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT album.*
    FROM @bae_import_list::pane_read::DraftLibraryAlbum(
        keys: (SELECT :key AS candidate_key)) AS album
"#
);

coven::read!(
    ShownPaneLeftOut(key: Option<bae_import::CandidateKey>),
    r#"
    SELECT unread.*
    FROM @bae_import_list::pane_read::DraftLeftOutFiles(
        keys: (SELECT :key AS candidate_key)) AS unread
    ORDER BY unread.position
"#
);

// The audio files the scan compared with one FILE line of a candidate's CUE
// sheet, in the folder's order, each with whether the line can play from it.
coven::read!(
    ShownSheetLineChoices(
        key: Option<bae_import::CandidateKey>,
        sheet: Option<String>,
        line: Option<String>,
    ) {
        audio_relative_path: String,
        offer: String,
        codec: Option<String>,
    },
    r#"
    SELECT choice.audio_relative_path, choice.offer, choice.codec
    FROM @bae_import_tables::folder_scans::row_fragments::CandidateSheetOffers AS choice
    CROSS JOIN @bae_import_tables::folder_scans::row_fragments::CandidateFiles AS file
        ON file.candidate_key = choice.candidate_key
        AND file.relative_path = choice.audio_relative_path
    WHERE choice.candidate_key = :key
        AND choice.sheet_relative_path = :sheet AND choice.file_reference = :line
    ORDER BY file.position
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
    follow(store, |key| PaneSummaryParams { key }, summary_of)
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
    follow(store, |key| PaneTracksParams { key }, mapping_rows::track_sides_of)
}

/// The files of the candidate's folder that no track of its draft plays from;
/// `None` when there are none or the candidate holds no draft.
pub(crate) fn subscribe_files(store: &Store) -> PaneRead<Vec<MappingFileRow>> {
    follow(store, |key| PaneUnplayedFilesParams { key }, mapping_rows::files_of)
}

/// The images of the candidate's folder, for a draft and for a release this
/// device imported; `None` when it has none.
pub(crate) fn subscribe_images(store: &Store) -> PaneRead<Vec<MappingImage>> {
    follow(store, |key| PaneImagesParams { key }, mapping_rows::images_of)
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

/// The audio files that the FILE line the request names can play from, and
/// those bae refuses for it; `None` for no line and for a line with no audio
/// file to list.
pub(crate) fn subscribe_sheet_line_choices(
    store: &Store,
) -> PaneRead<Vec<SheetBindingOption>, BridgeSheetLineId> {
    follow(
        store,
        |line: Option<BridgeSheetLineId>| match line {
            Some(line) => ShownSheetLineChoicesParams {
                key: Some(line.candidate_key.into()),
                sheet: Some(line.sheet_id),
                line: Some(line.file_reference),
            },
            None => ShownSheetLineChoicesParams { key: None, sheet: None, line: None },
        },
        |rows| {
            let choices = rows
                .into_iter()
                .map(|row| {
                    mapping_rows::sheet_choice_of(row.audio_relative_path, &row.offer, row.codec)
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok((!choices.is_empty()).then_some(choices))
        },
    )
}

/// A live read, set to no key, that runs the statement `params` makes of the
/// key it is set to and shows what `part` makes of its rows.
fn follow<Q, Part, Id>(
    store: &Store,
    params: fn(Option<Id>) -> Q,
    part: fn(Q::Rows) -> Result<Option<Part>, ImportError>,
) -> PaneRead<Part, Id>
where
    Q: coven::LiveReads,
    Part: Clone + PartialEq + Send + 'static,
    Id: Clone + PartialEq + Send + Sync + 'static,
{
    store
        .subscribe_reconfigurable(None, move |key: &Option<Id>| Ok(params(key.clone())))
        .process(move |_, rows| part(rows))
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
