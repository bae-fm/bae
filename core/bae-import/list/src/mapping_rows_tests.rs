//! The mapping table the import list reads for a candidate's pane: the draft's
//! tracks over the folder's audio, the sheets, files and images beside them.

use super::*;
use bae_catalogs::track_lengths::LENGTH_DISAGREEMENT_MS;
use bae_import_base::folder_scanner::{
    CandidateFileEdits, CategorizedFiles, SheetBindingOffer, SheetBindingOption, SheetPlace,
    SheetPlaceEdits, SheetReferenceOptions,
};
use bae_import_base::mapping::mapping_tracks;
use bae_import_base::pane::blank_candidate_draft;
use bae_import_base::test_fixtures::mapping_files::{cue_sheet_text, scan, write_flac};
use bae_import_base::types::{AudioFile, CandidateDraft};
use bae_import_base::watched_path::host_root;
use bae_import_base::ImportError;
use bae_import_base::MappingContainer;
use bae_import_base::SheetBound;
use bae_import_base::SheetLines;
use bae_import_base::TrackTableRow;
use bae_import_base::TrackTableRun;
use bae_types::pressing::{made_of, Medium};
use bae_util::test_files::TestFolder;

fn assign_discs(files: &mut CategorizedFiles, assignments: &[(&str, u32)]) {
    let mut sheet_places = SheetPlaceEdits::default();
    for (sheet_id, number) in assignments {
        sheet_places.set(
            (*sheet_id).to_string(),
            SheetPlace::On(bae_types::mediums::MediumSide::first_of(*number)),
        );
    }
    files
        .apply_candidate_file_edits(&CandidateFileEdits { sheet_places, ..Default::default() })
        .expect("disc assignments preserve a valid candidate");
}

/// The table's sides, none when it has no track.
fn table_sides(table: &MappingTable) -> &[TrackTableSide] {
    table.track_sides.as_deref().unwrap_or_default()
}

/// The folder's images, none when it holds no image.
fn table_images(table: &MappingTable) -> &[bae_import_base::MappingImage] {
    table.images.as_deref().unwrap_or_default()
}

/// The files no track plays from, none when there are none.
fn table_files(table: &MappingTable) -> &[MappingFileRow] {
    table.files.as_deref().unwrap_or_default()
}

fn mappings(table: &MappingTable) -> Vec<&TrackTableRow> {
    table.track_sides.iter().flatten().flat_map(TrackTableSide::rows).collect()
}

/// Every run of the table, side after side.
fn runs(table: &MappingTable) -> Vec<&TrackTableRun> {
    table.track_sides.iter().flatten().flat_map(|side| &side.runs).collect()
}

/// The name of each file a track plays whole, in table order.
fn file_names(runs: &[&TrackTableRun]) -> Vec<String> {
    runs.iter()
        .map(|run| match run {
            TrackTableRun::Track(TrackTableRow {
                source: bae_import_base::TrackSource::File { name },
                ..
            }) => name.clone(),
            other => panic!("expected a file row, got {other:?}"),
        })
        .collect()
}

/// A folder's files stored the way a scan stores them, with a draft over
/// them, in a library of its own.
struct StoredFolder {
    _db: bae_store::Store,
    _tmp: bae_util::test_files::TestFolder,
    tables: bae_import_tables::ImportTables,
    list: ImportList,
    key: bae_import_base::CandidateKey,
    hash: String,
}

impl StoredFolder {
    async fn of(files: &CategorizedFiles) -> Self {
        let (db, tmp) = bae_store::test_fixtures::empty_db(crate::TEST_SCHEMA).await;
        let folder = host_root("/music/Album");
        let hash =
            bae_import_tables::import_state::tests::store_candidate_state(&db, files, &folder)
                .await;
        Self {
            tables: bae_import_tables::ImportTables::new(db.clone()),
            list: ImportList::new(db.clone()),
            _db: db,
            _tmp: tmp,
            key: bae_import_base::CandidateKey::folder(&folder),
            hash,
        }
    }

    /// The table the pane draws over `draft`, which replaces the blank draft
    /// the scan stored.
    async fn table(&self, draft: &CandidateDraft) -> Result<MappingTable, ImportError> {
        self.tables.replace_draft_for_test(&self.hash, draft).await;
        self.list.load_mapping_table(&self.key).await
    }
}

/// The table the pane draws for `files` stored and `draft` over them.
async fn mapping_table(
    files: &CategorizedFiles,
    draft: &CandidateDraft,
) -> Result<MappingTable, ImportError> {
    StoredFolder::of(files).await.table(draft).await
}

/// The table the folder's blank draft renders.
async fn blank_table(files: &CategorizedFiles) -> MappingTable {
    mapping_table(files, &blank_candidate_draft(files))
        .await
        .expect("the blank draft's tracks play the folder's audio units in order")
}

/// The draft over `files` on `mediums`, each track at its (medium, side,
/// number).
fn numbered_draft(
    files: &CategorizedFiles,
    mediums: Vec<bae_types::mediums::ReleaseMedium>,
    places: &[(u16, u8, u32)],
) -> CandidateDraft {
    let mut draft = blank_candidate_draft(files);
    draft.mediums = mediums;
    for (track, (medium, side, number)) in draft.tracks.iter_mut().zip(places) {
        track.place = bae_types::mediums::TrackPlace {
            medium: std::num::NonZeroU16::new(*medium).expect("mediums count from one"),
            side: std::num::NonZeroU8::new(*side).expect("sides count from one"),
            number: std::num::NonZeroU32::new(*number).expect("numbers count from one"),
        };
    }
    draft
}

/// One record of two sides.
fn record() -> Vec<bae_types::mediums::ReleaseMedium> {
    vec![bae_types::mediums::ReleaseMedium {
        carrier: Some(Medium::Vinyl),
        sides: std::num::NonZeroU8::new(2).expect("two sides"),
    }]
}

fn positions(side: &TrackTableSide) -> Vec<&str> {
    side.rows().map(|row| row.position.as_str()).collect()
}

/// Every FILE entry of a CUE uses the same path resolution rule, so a sheet
/// whose references resolve by unique stem to one audio file each groups its
/// track rows, one sheet slice for each file.
#[tokio::test]
async fn multi_file_cue_groups_its_track_rows_by_unique_stem() {
    let tmp = TestFolder::new();
    for name in ["01 First.flac", "02 Second.flac", "03 Third.flac"] {
        write_flac(&tmp, name);
    }
    tmp.write(
        tmp.path().join("Album.cue"),
        "PERFORMER \"Artist Name\"\nTITLE \"Album Title\"\n\
             FILE \"01 First.wav\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n\
             FILE \"02 Second.wav\" WAVE\n  TRACK 02 AUDIO\n    INDEX 01 00:00:00\n\
             FILE \"03 Third.wav\" WAVE\n  TRACK 03 AUDIO\n    INDEX 01 00:00:00\n",
    );
    let files = scan(tmp.path());
    let table = blank_table(&files).await;
    let Some(bae_import_base::TrackTableRun::Sheet { sheet, rows }) =
        table.track_sides.as_ref().expect("the table's sides")[0].runs.first()
    else {
        panic!("the resolved CUE should group its track rows");
    };
    assert_eq!(sheet.bound, bae_import_base::SheetBound::DescribesFiles { audio_file_count: 3 });
    assert_eq!(
        rows.iter()
            .map(|row| match &row.track.file {
                Some(bae_import_base::AudioFile::SheetSlice { file_id, .. }) => file_id.as_str(),
                other => panic!("a CUE group should contain sheet slices, got {other:?}"),
            })
            .collect::<Vec<_>>(),
        vec!["01 First.flac", "02 Second.flac", "03 Third.flac"],
    );
}

/// Every audio row is one of the draft's tracks, and a rip log is carried
/// beside them, because a role is a fact about the folder. The folder's
/// image is in the gallery, so the files leave it out.
#[tokio::test]
async fn audio_rows_are_the_draft_s_tracks_and_the_rest_are_carried() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "01.flac");
    write_flac(&tmp, "02.flac");
    tmp.write("cover.jpg", fake_jpeg());
    tmp.write("rip.log", b"log");

    let files = scan(tmp.path());
    let table = blank_table(&files).await;
    let mappings = mappings(&table);

    assert_eq!(table_images(&table).len(), 1);
    let cover = files
        .files
        .iter()
        .find(|entry| entry.file.relative_path == "cover.jpg")
        .expect("the scan found cover.jpg");
    assert_eq!(
        table_images(&table)[0].file,
        cover.file.version.clone(),
        "the gallery draws the image at the version the scan read"
    );
    assert_eq!(file_names(&runs(&table)), ["01.flac", "02.flac"]);
    assert_eq!(mapping_tracks(&table), blank_candidate_draft(&files).release_edit().tracks);
    assert!(mappings.iter().all(|row| row.artist == bae_import_base::TrackArtistDisplay::Empty));
    let carried: Vec<(&str, MappingRole)> = table
        .files
        .iter()
        .flatten()
        .map(|row| match row {
            MappingFileRow::File(file) => (file.name.as_str(), file.role),
            other => panic!("expected a carried file, got {other:?}"),
        })
        .collect();
    assert_eq!(
        carried,
        [("rip.log", MappingRole::Document)],
        "the files hold no image the gallery shows"
    );
    // The scan stored the length of each unit with the files.
    assert_eq!(mappings[0].length_ms, 1_000);
}

/// An image bae cannot show stays in the files: a BMP, which a cover cannot be
/// made from, and a JPEG whose bytes are no JPEG's.
#[tokio::test]
async fn files_keep_the_images_the_gallery_does_not_show() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "01.flac");
    tmp.write("front.jpg", fake_jpeg());
    tmp.write("scan.bmp", b"BM0000");
    tmp.write("broken.jpg", b"not a jpeg");

    let files = scan(tmp.path());
    let table = blank_table(&files).await;
    let listed: Vec<&str> = table
        .files
        .iter()
        .flatten()
        .map(|row| match row {
            MappingFileRow::File(file) => file.name.as_str(),
            other => panic!("expected a carried file, got {other:?}"),
        })
        .collect();
    assert_eq!(listed, ["broken.jpg", "scan.bmp"]);
}

/// The table counts the track rows nobody has named: a blank title, or one
/// of only spaces, which committing replaces with the file's name.
#[tokio::test]
async fn mapping_statement_counts_untitled_tracks_as_str_trim_does() {
    let tmp = TestFolder::new();
    for name in ["01.flac", "02.flac", "03.flac"] {
        write_flac(&tmp, name);
    }
    let files = scan(tmp.path());
    assert_eq!(blank_table(&files).await.untitled_track_count, 3);
    let mut draft = blank_candidate_draft(&files);
    draft.tracks[0].edit.title = "Intro".into();
    draft.tracks[1].edit.title = "   ".into();
    let table = mapping_table(&files, &draft)
        .await
        .expect("the draft's tracks play the folder's audio units in order");
    assert_eq!(table.untitled_track_count, 2);

    // Every character `str::trim` removes counts as blank, and a zero-width
    // space, which it keeps, names the track.
    draft.tracks[0].edit.title = "\u{3000}\u{a0}\t".into();
    draft.tracks[1].edit.title = "\u{200b}".into();
    let table = mapping_table(&files, &draft).await.unwrap();
    assert_eq!(table.untitled_track_count, 2);
}

/// A row shows the length its audio measures, the one the import stores; the
/// length its source lists is beside it only when more than three seconds
/// away.
#[tokio::test]
async fn a_row_shows_the_length_its_audio_measures() {
    let tmp = TestFolder::new();
    for number in 1..=2 {
        write_flac(&tmp, format!("{number:02}.flac"));
    }
    let files = scan(tmp.path());
    let mut draft = blank_candidate_draft(&files);
    draft.tracks[0].stated_length_ms = Some(2_500);
    draft.tracks[1].stated_length_ms = Some(200_000);
    let table = mapping_table(&files, &draft).await.unwrap();
    let rows = mappings(&table);
    assert_eq!((rows[0].length_ms, rows[0].listed_length_ms), (1_000, None));
    assert_eq!((rows[1].length_ms, rows[1].listed_length_ms), (1_000, Some(200_000)));
}

/// A row with no listed length shows its audio's own and nothing beside it.
#[tokio::test]
async fn a_track_with_no_listed_length_shows_only_its_audio_s() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "01.flac");
    let files = scan(tmp.path());

    let table = blank_table(&files).await;

    let mapping = mappings(&table)[0];
    assert_eq!((mapping.length_ms, mapping.listed_length_ms), (1_000, None));
}

/// Exactly the limit is not a difference; a millisecond past it is.
#[tokio::test]
async fn a_listed_length_shows_only_past_three_seconds() {
    let tmp = TestFolder::new();
    for number in 1..=2 {
        write_flac(&tmp, format!("{number:02}.flac"));
    }
    let files = scan(tmp.path());
    let mut draft = blank_candidate_draft(&files);
    draft.tracks[0].stated_length_ms = Some(1_000 + LENGTH_DISAGREEMENT_MS);
    draft.tracks[1].stated_length_ms = Some(1_000 + LENGTH_DISAGREEMENT_MS + 1);
    let table = mapping_table(&files, &draft).await.unwrap();
    let rows = mappings(&table);
    assert_eq!(rows[0].listed_length_ms, None);
    assert_eq!(rows[1].listed_length_ms, Some(1_000 + LENGTH_DISAGREEMENT_MS + 1));
}

/// The table letters the sides after Z AA, AB, …, as `side_letters` does.
#[tokio::test]
async fn mapping_statement_letters_sides_past_z() {
    let tmp = TestFolder::new();
    for number in 1..=28 {
        write_flac(&tmp, format!("{number:02}.flac"));
    }
    let files = scan(tmp.path());
    let places: Vec<(u16, u8, u32)> = (1..=28).map(|side| (1, side, 1)).collect();
    let draft = numbered_draft(
        &files,
        vec![bae_types::mediums::ReleaseMedium {
            carrier: Some(Medium::Vinyl),
            sides: std::num::NonZeroU8::new(28).unwrap(),
        }],
        &places,
    );
    let table = mapping_table(&files, &draft).await.unwrap();
    let letters: Vec<String> = table
        .track_sides
        .iter()
        .flatten()
        .map(|side| match &side.side {
            bae_types::mediums::TrackSide::Sided { side_letter } => side_letter.clone(),
            other => panic!("a record's side, got {other:?}"),
        })
        .collect();
    let expected: Vec<String> = (1..=28).map(bae_types::mediums::side_letters).collect();
    assert_eq!(letters, expected);
    assert_eq!(
        (letters[25].as_str(), letters[26].as_str(), letters[27].as_str()),
        ("Z", "AA", "AB")
    );
}

/// The folder's images are one gallery beside the table rows.
#[tokio::test]
async fn the_folder_s_images_are_a_gallery_beside_the_table_rows() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "01.flac");
    tmp.write("cover.jpg", fake_jpeg());
    tmp.write("back.jpg", fake_jpeg());
    tmp.create_folder(tmp.path().join("scans"));
    for name in ["scan1.jpg", "scan2.jpg", "scan3.jpg"] {
        tmp.write(tmp.path().join("scans").join(name), fake_jpeg());
    }

    let table = blank_table(&scan(tmp.path())).await;

    assert_eq!(table_images(&table).len(), 5);
    assert_eq!(
        table_images(&table).iter().map(|image| image.file_id.as_str()).collect::<Vec<_>>(),
        ["back.jpg", "cover.jpg", "scans/scan1.jpg", "scans/scan2.jpg", "scans/scan3.jpg",],
        "the gallery preserves the scan's authoritative order"
    );
    // A directory of images is not collapsed away from the gallery — its
    // files are in it, each with the path a thumbnail reads.
    assert!(table
        .images
        .iter()
        .flatten()
        .any(|image| image.file_id == "scans/scan1.jpg" && tmp.exists(&image.file.path)));
    assert_eq!(table_sides(&table).len(), 1);
    assert_eq!(file_names(&runs(&table))[0], "01.flac");
}

/// A bound sheet is one group row over its entries: the entries carry where
/// the sheet starts each in its image on the left, and on the right each is
/// the draft's track on that slice, whose title is the only title the row
/// carries.
#[tokio::test]
async fn a_sheet_s_entries_carry_their_starts_and_bind_to_its_slices() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "CDImage.flac");
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 3));

    let files = scan(tmp.path());
    let mut draft = blank_candidate_draft(&files);
    for (index, track) in draft.tracks.iter_mut().enumerate() {
        track.edit.title = format!("Track Title {}", index + 1);
    }
    let table = mapping_table(&files, &draft).await.unwrap();

    let [TrackTableRun::Sheet { sheet, rows: entries }] = runs(&table).as_slice() else {
        panic!("the sheet is the folder's only run, got {:?}", table_sides(&table));
    };
    assert_eq!(sheet.sheet_id, "CDImage.cue");
    assert_eq!(
        sheet.assigned.as_ref().map(|choice| choice.side),
        Some(bae_types::mediums::MediumSide::first_of(1))
    );
    assert_eq!(
        sheet.bound_audio,
        SheetLines::One(SheetReferenceOptions {
            file_reference: "CDImage.flac".into(),
            bound: Some(MappingContainer {
                file_id: "CDImage.flac".into(),
                name: "CDImage.flac".into()
            }),
            options: vec![SheetBindingOption {
                file_id: "CDImage.flac".into(),
                name: "CDImage.flac".into(),
                offer: SheetBindingOffer::Offered,
            }],
        })
    );
    assert_eq!(sheet.unbound_references, SheetLines::None);
    let SheetBound::Describes(container) = &sheet.bound else {
        panic!("expected a bound sheet, got {:?}", sheet.bound);
    };
    assert_eq!(container.name, "CDImage.flac");
    assert_eq!(entries.len(), 3);

    for (index, entry) in entries.iter().enumerate() {
        assert_eq!(entry.position, (index + 1).to_string());
        // The sheet's INDEX 01 lines are 00:00:00, 00:00:15 and 00:00:30, in
        // CUE frames of 1/75 second.
        assert_eq!(
            entry.source,
            bae_import_base::TrackSource::SheetSlice { start_ms: index as u64 * 200 }
        );
        // The first entries end at the next sheet boundary; the final entry
        // ends at the container duration already stored by the scan.
        assert_eq!(entry.length_ms, if index < 2 { 200 } else { 600 });
        assert_eq!(
            entry.track.file,
            Some(AudioFile::SheetSlice {
                file_id: "CDImage.flac".to_string(),
                sheet_id: "CDImage.cue".to_string(),
                index: index as u32,
            }),
        );
        // The right half is the draft's tracklist, not the sheet's.
        assert_eq!(entry.track.title, format!("Track Title {}", index + 1));
    }
}

#[tokio::test]
async fn standalone_tracks_are_sectioned_by_release_side() {
    let tmp = TestFolder::new();
    for number in 1..=4 {
        write_flac(&tmp, format!("{number:02}.flac"));
    }

    let files = scan(tmp.path());
    let draft = numbered_draft(&files, record(), &[(1, 1, 1), (1, 1, 2), (1, 2, 1), (1, 2, 2)]);
    let table = mapping_table(&files, &draft).await.unwrap();

    assert_eq!(table_sides(&table).len(), 2);
    assert_eq!(
        table_sides(&table)[0].side,
        bae_types::mediums::TrackSide::Sided { side_letter: "A".to_string() }
    );
    assert_eq!(
        table_sides(&table)[1].side,
        bae_types::mediums::TrackSide::Sided { side_letter: "B".to_string() }
    );
    assert_eq!(positions(&table_sides(&table)[0]), ["A1", "A2"]);
    assert_eq!(positions(&table_sides(&table)[1]), ["B1", "B2"]);
}

#[tokio::test]
async fn each_cue_is_one_section_on_its_assigned_disc() {
    let tmp = TestFolder::new();
    for stem in ["alpha", "beta"] {
        write_flac(&tmp, format!("{stem}.flac"));
        tmp.write(
            tmp.path().join(format!("{stem}.cue")),
            cue_sheet_text(&format!("{stem}.flac"), 2),
        );
    }

    let mut files = scan(tmp.path());
    assign_discs(&mut files, &[("alpha.cue", 2), ("beta.cue", 1)]);
    let draft = numbered_draft(
        &files,
        vec![
            bae_types::mediums::ReleaseMedium::one_sided(Some(Medium::Cd)),
            bae_types::mediums::ReleaseMedium::one_sided(Some(Medium::Cd)),
        ],
        &[(1, 1, 1), (1, 1, 2), (2, 1, 1), (2, 1, 2)],
    );
    let table = mapping_table(&files, &draft).await.unwrap();

    assert_eq!(table_sides(&table).len(), 2);
    for (side, (disc, sheet_id)) in
        table_sides(&table).iter().zip([(1, "beta.cue"), (2, "alpha.cue")])
    {
        assert_eq!(side.side, bae_types::mediums::TrackSide::Disc { disc });
        let [TrackTableRun::Sheet { sheet, rows: entries }] = side.runs.as_slice() else {
            panic!("a CUE disc is represented by its sheet and entries");
        };
        assert_eq!(sheet.sheet_id, sheet_id);
        assert_eq!(entries.len(), 2);
        assert_eq!(positions(side), ["1", "2"]);
    }
}

/// A release that lays one sheet's entries across two sides of a record heads
/// each side's run of them with the sheet.
#[tokio::test]
async fn mapping_statement_names_a_split_sheet_again_on_the_next_side() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "LP.flac");
    tmp.write("LP.cue", cue_sheet_text("LP.flac", 4));

    let files = scan(tmp.path());
    let draft = numbered_draft(&files, record(), &[(1, 1, 1), (1, 1, 2), (1, 2, 1), (1, 2, 2)]);
    let table = mapping_table(&files, &draft).await.unwrap();

    assert_eq!(table_sides(&table).len(), 2);
    for (side, letter) in table_sides(&table).iter().zip(["A", "B"]) {
        assert_eq!(
            side.side,
            bae_types::mediums::TrackSide::Sided { side_letter: letter.to_string() }
        );
        let [TrackTableRun::Sheet { sheet, rows: entries }] = side.runs.as_slice() else {
            panic!("each side's entries sit under the sheet");
        };
        assert_eq!(sheet.sheet_id, "LP.cue");
        assert_eq!(entries.len(), 2);
    }
}

/// A side holding loose files and a sheet's entries is one side, headed once,
/// with a run for the loose rows and a run for the sheet; the sheet's entries
/// that the release places on the next side start that side under the sheet
/// again.
#[tokio::test]
async fn mapping_statement_heads_each_side_once_however_many_runs() {
    let tmp = TestFolder::new();
    for name in ["01.flac", "02.flac", "LP.flac"] {
        write_flac(&tmp, name);
    }
    tmp.write("LP.cue", cue_sheet_text("LP.flac", 2));

    let files = scan(tmp.path());
    let draft = numbered_draft(&files, record(), &[(1, 1, 1), (1, 1, 2), (1, 1, 3), (1, 2, 1)]);
    let table = mapping_table(&files, &draft).await.unwrap();

    let [side_a, side_b] = table_sides(&table) else {
        panic!("one side per side letter, got {:?}", table_sides(&table));
    };
    assert_eq!(side_a.side, bae_types::mediums::TrackSide::Sided { side_letter: "A".to_string() });
    let [first, second, TrackTableRun::Sheet { sheet, rows: entries }] = side_a.runs.as_slice()
    else {
        panic!("side A holds the loose files, then the sheet: {:?}", side_a.runs);
    };
    assert_eq!(file_names(&[first, second]), ["01.flac", "02.flac"]);
    assert_eq!(sheet.sheet_id, "LP.cue");
    assert_eq!(entries.len(), 1);
    assert_eq!(positions(side_a), ["A1", "A2", "A3"]);
    assert_eq!(side_b.side, bae_types::mediums::TrackSide::Sided { side_letter: "B".to_string() });
    let [TrackTableRun::Sheet { sheet, rows: entries }] = side_b.runs.as_slice() else {
        panic!("side B's entry sits under the sheet: {:?}", side_b.runs);
    };
    assert_eq!(sheet.sheet_id, "LP.cue");
    assert_eq!(entries.len(), 1);
}

/// The tracks the commit writes are the table's own rows, in the order the
/// table lays them out, each addressable on its own.
#[tokio::test]
async fn the_commit_tracks_are_the_table_s_rows_in_order() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "CDImage.flac");
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 2));
    write_flac(&tmp, "bonus.flac");
    tmp.write("cover.jpg", fake_jpeg());

    let files = scan(tmp.path());
    let table = blank_table(&files).await;

    let tracks = mapping_tracks(&table);
    assert_eq!(
        tracks.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
        vec!["candidate-track-0", "candidate-track-1", "candidate-track-2"],
    );
    // The cover is not a track, and the bonus file leads the sheet's two
    // slices exactly as the folder's audio units do (case-insensitive name
    // order).
    assert_eq!(
        tracks.iter().map(|t| t.file.clone()).collect::<Vec<_>>(),
        vec![
            Some(AudioFile::Standalone { file_id: "bonus.flac".to_string() }),
            Some(AudioFile::SheetSlice {
                file_id: "CDImage.flac".to_string(),
                sheet_id: "CDImage.cue".to_string(),
                index: 0,
            }),
            Some(AudioFile::SheetSlice {
                file_id: "CDImage.flac".to_string(),
                sheet_id: "CDImage.cue".to_string(),
                index: 1,
            }),
        ],
    );
}

/// A draft whose tracks are not units of the folder's audio in its order is a
/// stored state that contradicts the folder, and drawing it is refused rather
/// than pairing rows with the wrong audio.
#[tokio::test]
async fn mapping_statement_refuses_a_draft_track_whose_unit_differs() {
    let tmp = TestFolder::new();
    for number in 1..=2 {
        write_flac(&tmp, format!("{number:02}.flac"));
    }
    let files = scan(tmp.path());

    let mut swapped = blank_candidate_draft(&files);
    swapped.tracks.swap(0, 1);
    assert!(matches!(mapping_table(&files, &swapped).await, Err(ImportError::Internal { .. })));

    let mut long = blank_candidate_draft(&files);
    long.tracks.push(long.tracks[0].clone());
    assert!(matches!(mapping_table(&files, &long).await, Err(ImportError::Internal { .. })));
}

/// A sheet whose `FILE` directive names audio that is not in the folder
/// describes nothing — and says what it was looking for, so the header can
/// state it while it offers the folder's own audio instead. It also carries
/// its own path, which is what opens it in the document viewer.
#[tokio::test]
async fn a_sheet_that_describes_nothing_says_what_it_asked_for() {
    let tmp = TestFolder::new();
    // Two audio files beside a one-file sheet: nothing for it to take as a
    // last resort, so it describes nothing.
    write_flac(&tmp, "01.flac");
    write_flac(&tmp, "02.flac");
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.wav", 3));

    let table = blank_table(&scan(tmp.path())).await;
    // The sheet is named where it sits on disk, after the loose audio that
    // sorts before it — a sheet that carves nothing occupies no run.
    let Some(MappingFileRow::Sheet(sheet)) =
        table_files(&table).iter().find(|row| matches!(row, MappingFileRow::Sheet(_)))
    else {
        panic!("expected a sheet row among {:?}", table_files(&table));
    };
    assert_eq!(sheet.bound, SheetBound::Unresolved { requested: vec!["CDImage.wav".to_string()] },);
}

/// A sheet of data tracks alone has no track to play and so no `FILE` line to
/// fill: it asks for nothing and has no line to bind.
#[tokio::test]
async fn a_sheet_with_no_track_to_play_asks_for_nothing() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "01.flac");
    tmp.write(
        "CDImage.cue",
        "FILE \"CDImage.bin\" BINARY\n TRACK 01 MODE1/2352\n INDEX 01 00:00:00\n",
    );

    let table = blank_table(&scan(tmp.path())).await;
    let Some(MappingFileRow::Sheet(sheet)) =
        table_files(&table).iter().find(|row| matches!(row, MappingFileRow::Sheet(_)))
    else {
        panic!("expected a sheet row among {:?}", table_files(&table));
    };
    assert_eq!(sheet.bound, SheetBound::DescribesNothing);
    assert_eq!(sheet.bound_audio, SheetLines::None);
    assert_eq!(sheet.unbound_references, SheetLines::None);
}

/// The projection keeps the two meanings of a sheet separate: one that carves
/// audio heads those track rows, while one that carves nothing remains a file
/// the user can resolve from the files section.
#[tokio::test]
async fn associated_sheets_group_tracks_and_unassociated_sheets_remain_files() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "disc.flac");
    tmp.write("disc.cue", cue_sheet_text("disc.flac", 2));
    tmp.write("unresolved.cue", cue_sheet_text("absent.wav", 2));

    let table = blank_table(&scan(tmp.path())).await;

    assert!(matches!(
        runs(&table).as_slice(),
        [TrackTableRun::Sheet { sheet, rows: entries }]
            if sheet.sheet_id == "disc.cue" && entries.len() == 2
    ));
    assert!(matches!(
        table_files(&table),
        [MappingFileRow::Sheet(sheet)] if sheet.sheet_id == "unresolved.cue"
    ));
}

/// Projecting the table reads no audio at all. The lengths come from the
/// layout the scan stored with the files, so re-opening a candidate costs
/// nothing on disk however often it happens — which is what lets the pane
/// draw itself from a query.
#[tokio::test]
async fn projecting_the_table_opens_no_audio() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "CDImage.flac");
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 2));
    write_flac(&tmp, "bonus.flac");

    let files = scan(tmp.path());
    let stored = StoredFolder::of(&files).await;
    let opens_after_probing: Vec<u64> = ["CDImage.flac", "bonus.flac"]
        .iter()
        .map(|name| bae_audio::test_reads::probes(&tmp.path().join(name)))
        .collect();

    let draft = blank_candidate_draft(&files);
    let first = stored.table(&draft).await.unwrap();
    let second = stored.table(&draft).await.unwrap();

    for (index, name) in ["CDImage.flac", "bonus.flac"].iter().enumerate() {
        assert_eq!(
            bae_audio::test_reads::probes(&tmp.path().join(name)),
            opens_after_probing[index],
            "{name} must not be read again by projecting the table",
        );
    }
    assert_eq!(mapping_tracks(&first), mapping_tracks(&second));
}

/// JPEG magic bytes — what the scan's image validation reads.
fn fake_jpeg() -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]
}

#[tokio::test]
async fn invalid_cue_times_are_not_reported_as_missing_audio() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "disc.flac");
    tmp.write("disc.cue", cue_sheet_text("disc.flac", 7));
    let table = blank_table(&scan(tmp.path())).await;
    let MappingFileRow::Sheet(sheet) = &table_files(&table)[0] else {
        panic!("the refused CUE remains listed");
    };
    assert_eq!(sheet.bound, SheetBound::RefusedTiming);
    assert_eq!(
        sheet.bound_audio,
        SheetLines::One(SheetReferenceOptions {
            file_reference: "disc.flac".into(),
            bound: Some(MappingContainer { file_id: "disc.flac".into(), name: "disc.flac".into() }),
            options: vec![SheetBindingOption {
                file_id: "disc.flac".into(),
                name: "disc.flac".into(),
                offer: SheetBindingOffer::RefusedTiming,
            }],
        })
    );
    assert_eq!(sheet.unbound_references, SheetLines::None);
}

#[tokio::test]
async fn partial_sheet_keeps_assigned_and_missing_references_even_without_choices() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "first.flac");
    tmp.write("album.cue", "FILE \"first.wav\" WAVE\n TRACK 01 AUDIO\n INDEX 01 00:00:00\nFILE \"absent.wav\" WAVE\n TRACK 02 AUDIO\n INDEX 01 00:00:00\n");
    let table = blank_table(&scan(tmp.path())).await;
    let MappingFileRow::Sheet(sheet) = &table_files(&table)[0] else {
        panic!("partial CUE remains listed");
    };
    assert_eq!(sheet.bound, SheetBound::Unresolved { requested: vec!["absent.wav".into()] });
    assert_eq!(
        sheet.bound_audio,
        SheetLines::One(SheetReferenceOptions {
            file_reference: "first.wav".into(),
            bound: Some(MappingContainer {
                file_id: "first.flac".into(),
                name: "first.flac".into()
            }),
            options: vec![SheetBindingOption {
                file_id: "first.flac".into(),
                name: "first.flac".into(),
                offer: SheetBindingOffer::Offered
            }],
        })
    );
    assert_eq!(
        sheet.unbound_references,
        SheetLines::One(SheetReferenceOptions {
            file_reference: "absent.wav".into(),
            bound: None,
            options: vec![]
        })
    );
}

#[tokio::test]
async fn codec_refusal_does_not_invent_a_current_assignment() {
    let tmp = TestFolder::new();
    tmp.copy_fixture(
        bae_audio::test_fixtures::audio_format_dir().join("placeholder-mp3.mp3"),
        tmp.path().join("disc.mp3"),
    );
    tmp.write("disc.cue", cue_sheet_text("disc.mp3", 1));
    let table = blank_table(&scan(tmp.path())).await;
    let MappingFileRow::Sheet(sheet) = &table_files(&table)[0] else {
        panic!("refused CUE remains listed");
    };
    assert_eq!(sheet.bound, SheetBound::RefusedCodec { codec: "MP3".into() });
    assert_eq!(sheet.bound_audio, SheetLines::None);
    assert_eq!(
        sheet.unbound_references,
        SheetLines::One(SheetReferenceOptions {
            file_reference: "disc.mp3".into(),
            bound: None,
            options: vec![SheetBindingOption {
                file_id: "disc.mp3".into(),
                name: "disc.mp3".into(),
                offer: SheetBindingOffer::RefusedCodec { codec: "MP3".into() }
            }],
        })
    );
}

#[tokio::test]
async fn the_first_of_competing_sheets_carves_and_the_rest_stay_listed() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "disc.flac");
    for name in ["first.cue", "second.cue"] {
        tmp.write(name, cue_sheet_text("disc.flac", 2));
    }
    let table = blank_table(&scan(tmp.path())).await;
    assert!(matches!(
        runs(&table).as_slice(),
        [TrackTableRun::Sheet { sheet, rows: entries }]
            if sheet.sheet_id == "first.cue" && entries.len() == 2
    ));
    // The sheet that lost the container stays listed, ignored, still bound
    // to it and still offering it, so a person can make it the one that
    // carves instead.
    let [MappingFileRow::Sheet(sheet)] = table_files(&table) else {
        panic!("the competing CUE remains listed: {:?}", table_files(&table));
    };
    assert_eq!(sheet.sheet_id, "second.cue");
    assert_eq!(sheet.assigned, None);
    assert!(
        matches!(&sheet.bound, SheetBound::Describes(container) if container.file_id == "disc.flac")
    );
    let SheetLines::One(reference) = &sheet.bound_audio else {
        panic!("the sheet's one line plays audio: {:?}", sheet.bound_audio);
    };
    assert_eq!(reference.bound.as_ref().map(|file| file.file_id.as_str()), Some("disc.flac"));
}

/// A CUE's slices on a draft whose medium states no carrier read as one flat
/// run: the folder's sheets do not make up sides the draft never named, even
/// where the pressing says it is a record.
#[tokio::test]
async fn source_disc_assignments_do_not_invent_sides() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "disc.flac");
    tmp.write("disc.cue", cue_sheet_text("disc.flac", 3));
    let files = scan(tmp.path());
    let mut draft = blank_candidate_draft(&files);
    draft.pressing.facts = made_of(Medium::Vinyl, 1);
    let table = mapping_table(&files, &draft).await.unwrap();
    assert!(
        table
            .track_sides
            .iter()
            .flatten()
            .all(|side| { !matches!(side.side, bae_types::mediums::TrackSide::Sided { .. }) }),
        "available CUE audio does not establish vinyl sides"
    );
    let positions: Vec<_> = mappings(&table).into_iter().map(|row| row.position.as_str()).collect();
    assert_eq!(positions, ["1", "2", "3"]);
}

/// A sheet naming two audio files heads its entries as one group, and once
/// ignored stays a listed file still describing both — all without opening
/// either file again.
#[tokio::test]
async fn a_multi_file_sheet_stays_described_when_ignored_without_probing() {
    let tmp = TestFolder::new();
    for name in ["first.flac", "second.flac"] {
        write_flac(&tmp, name);
    }
    tmp.write("album.cue", "FILE \"first.wav\" WAVE\n TRACK 01 AUDIO\n INDEX 01 00:00:00\n TRACK 02 AUDIO\n INDEX 01 00:00:15\nFILE \"second.wav\" WAVE\n TRACK 03 AUDIO\n INDEX 01 00:00:00\n");
    let mut files = scan(tmp.path());
    let opens = ["first.flac", "second.flac"]
        .map(|name| bae_audio::test_reads::probes(&tmp.path().join(name)));
    let expected = vec![
        SheetReferenceOptions {
            file_reference: "first.wav".into(),
            bound: Some(MappingContainer {
                file_id: "first.flac".into(),
                name: "first.flac".into(),
            }),
            options: vec![SheetBindingOption {
                file_id: "first.flac".into(),
                name: "first.flac".into(),
                offer: SheetBindingOffer::Offered,
            }],
        },
        SheetReferenceOptions {
            file_reference: "second.wav".into(),
            bound: Some(MappingContainer {
                file_id: "second.flac".into(),
                name: "second.flac".into(),
            }),
            options: vec![SheetBindingOption {
                file_id: "second.flac".into(),
                name: "second.flac".into(),
                offer: SheetBindingOffer::Offered,
            }],
        },
    ];
    let table = blank_table(&files).await;
    let [TrackTableRun::Sheet { sheet, rows: entries }] = runs(&table).as_slice() else {
        panic!("the CUE heads its entries");
    };
    assert_eq!(sheet.bound, SheetBound::DescribesFiles { audio_file_count: 2 });
    assert_eq!(sheet.bound_audio, SheetLines::Several(expected.clone()));
    assert_eq!(sheet.unbound_references, SheetLines::None);
    assert_eq!(entries.len(), 3);

    let mut sheet_places = SheetPlaceEdits::default();
    sheet_places.set("album.cue".into(), SheetPlace::Ignored);
    files
        .apply_candidate_file_edits(&CandidateFileEdits { sheet_places, ..Default::default() })
        .unwrap();
    let table = blank_table(&files).await;
    let MappingFileRow::Sheet(sheet) = &table_files(&table)[0] else {
        panic!("ignored CUE remains a file");
    };
    assert_eq!(sheet.assigned, None);
    assert_eq!(sheet.bound, SheetBound::DescribesFiles { audio_file_count: 2 });
    assert_eq!(sheet.bound_audio, SheetLines::Several(expected.clone()));
    assert_eq!(sheet.unbound_references, SheetLines::None);
    for (name, count) in ["first.flac", "second.flac"].into_iter().zip(opens) {
        assert_eq!(bae_audio::test_reads::probes(&tmp.path().join(name)), count);
    }
}

#[test]
fn a_mapping_file_s_audition_target_survives_its_json() {
    for target in [
        None,
        Some(bae_track_audio::PreviewTarget::whole_file("disc/01.flac".into())),
        Some(bae_track_audio::PreviewTarget::sample_range(
            "disc/02.flac".into(),
            4_410,
            Some(88_200),
        )),
    ] {
        let file = MappingFile {
            file_id: "disc/01.flac".to_string(),
            name: "01.flac".to_string(),
            size: 1_024,
            audition: target
                .map(|target| bae_import_base::FileAudition { target, previewing: false }),
            role: MappingRole::Audio,
        };
        let json = serde_json::to_string(&file).unwrap();
        assert_eq!(serde_json::from_str::<MappingFile>(&json).unwrap(), file);
    }
}

#[path = "mapping_sheet_place_tests.rs"]
pub mod sheet_places;
