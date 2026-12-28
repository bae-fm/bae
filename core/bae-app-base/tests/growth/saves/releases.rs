//! The saves of a release: what the release editor saves of one imported with a
//! CUE sheet, what its album holds, its cover, and its deletion.

use crate::library::{credited_album, person, GrownLibrary};
use bae_app_base::test_libraries::TestLibrary;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::discogs::DiscogsFormat;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::records::LookupRef;
use bae_identify::PressingLink;
use bae_import::folder_scanner::{CandidateFileEdits, SheetPlace, UserSheetBinding};
use bae_import::{
    AlbumPick, CandidateEditField, Credited, DraftFieldEdit, GonePick, LostTrackData,
    PersonAssignment, ReleaseEditForm,
};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{test_cover, test_cover_lists};
use bae_records::DbScrubPoints;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};
use bae_types::mediums::MediumSide;
use bae_types::track_audio::ScrubPoint;
use bae_util::test_files::TestFolder;
use bae_util::test_ids::test_uuid;
use std::collections::HashMap;

/// The audio file that the sheet of the imported release names.
const IMAGE: &str = "Test Album.flac";

/// The CUE sheet of the imported release.
const SHEET: &str = "Test Album.cue";

/// The titles and lengths of the tracks that the sheet cuts.
const TRACKS: [(&str, &str); 3] =
    [("Track One", "0:10"), ("Track Two", "0:10"), ("Track Three", "0:10")];

/// More releases than keep the covers that the catalogs offered.
const MORE_COVER_LISTS_THAN_KEPT: usize = 101;

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let preferences = bae_preferences::PreferencesRow::new(library.store.clone());
    preferences.set_identify_automatically(false).await.unwrap();
    let files = TestFolder::new();
    let fakes = FakeCatalogs::offline();
    let opened = TestLibrary::open(
        library.store.clone(),
        bae_app_dir::AppDir::under_home(files.path()).unwrap(),
        fakes.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let release = imported(&opened, &fakes, &files).await;
    completed(library, &opened, &release).await;
    typed(&opened, &release).await;
    applied(&opened, &fakes, &release).await;
    sheeted(&opened, &files, &release).await;
    filed(&opened, &release).await;
    covered(library, &opened, &release).await;
    opened.records().delete_requested_release(&release).await.unwrap();
    opened.records().delete_requested_album(&credited_album(9)).await.unwrap();
    opened.closing().cancel();
}

/// The release imported from a folder in `files`: three tracks that a CUE
/// sheet cuts from one audio file.
async fn imported(library: &TestLibrary, fakes: &FakeCatalogs, files: &TestFolder) -> String {
    let fixtures = bae_audio::test_fixtures::cue_flac_dir();
    let folder = files.path().join("sheeted");
    files.create_folder(&folder);
    for name in [IMAGE, SHEET] {
        files.copy_fixture(fixtures.join(name), folder.join(name));
    }
    let mut release =
        bae_catalogs::test_releases::discogs_test_release("sheeted", "Test Album", &TRACKS);
    release.barcodes = vec!["012345678905".to_string()];
    release.formats = vec![DiscogsFormat {
        name: "CD".to_string(),
        qty: "2".to_string(),
        descriptions: vec!["Album".to_string(), "Reissue".to_string()],
        text: None,
    }];
    for (track, position) in release.tracklist.iter_mut().zip(["1-1", "1-2", "2-1"]) {
        track.position = position.to_string();
    }
    library.import_folder(folder, fakes.seed_discogs_test_release(release)).await
}

/// What an import stores of a release that this one lacks: credits, a work, the
/// decisions about its sheet, the pictures in its files and the points where a
/// scrub starts to decode.
async fn completed(library: &GrownLibrary, opened: &TestLibrary, release: &str) {
    let records = opened.records();
    let track = records.get_tracks_for_release(release).await.unwrap()[0].id.clone();
    let (person, work) = (person(), test_uuid("the release's work"));
    let role = || (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Producer));
    RecordsFixture::new()
        .work(&work, "Work Title")
        .performs(&track, &work)
        .track_credits(&track, &[&person])
        .release_role(&test_uuid("the release's role"), release, &person, role())
        .track_role(&test_uuid("the track's role"), &track, &person, role())
        .write(records)
        .await;

    let ids: HashMap<String, String> = records
        .get_files_for_release(release)
        .await
        .unwrap()
        .into_iter()
        .map(|file| (file.original_filename, file.id))
        .collect();
    let mut decided = CandidateFileEdits::default();
    decided.sheet_places.set(SHEET.into(), SheetPlace::On(MediumSide::first_of(1)));
    let bound = UserSheetBinding::Describes { file_id: IMAGE.into() };
    decided.sheet_bindings.set_reference(SHEET.into(), IMAGE.into(), bound);
    let tables = library.folders.library.tables();
    tables.store_release_sheet_decisions_for_test(decided, ids.clone()).await.unwrap();

    crate::extras::preview(&library.store, ids[SHEET].clone()).await;
    let picture = crate::extras::embedded(
        test_uuid("the release's embedded picture"),
        release,
        vec![ids[IMAGE].clone()],
    );
    records.write_embedded_picture_for_test(picture).await.unwrap();
    let segment = &records.get_release_audio(release).await.unwrap().segments[0];
    let points = DbScrubPoints {
        audio_segment_id: segment.id.clone(),
        points: vec![ScrubPoint { sample: 0, byte: 0, exact_from: 0 }],
    };
    records.insert_scrub_points_for_test(&points).await.unwrap();
}

/// Save `edit` of what the release editor opens with on `release`.
async fn saved(
    library: &TestLibrary,
    release: &str,
    edit: impl FnOnce(ReleaseEditForm) -> ReleaseEditForm,
) {
    let editor = library.release_editor();
    let form = edit(editor.open_release_edit(release).await.unwrap());
    editor.save_release_edit(form, GonePick::Refuse, LostTrackData::Accept, None).await.unwrap();
}

fn text(mut form: ReleaseEditForm, field: CandidateEditField, value: &str) -> ReleaseEditForm {
    form.set_field(DraftFieldEdit::Text { field, value: value.to_string() }).unwrap();
    form
}

/// Fields that the person types, and each value of the release replaced.
async fn typed(library: &TestLibrary, release: &str) {
    saved(library, release, |form| {
        let form = text(form, CandidateEditField::AlbumTitle, "Other Title");
        text(form, CandidateEditField::PressingYear, "1999")
    })
    .await;
    let editor = library.release_editor();
    let form = editor.open_release_edit(release).await.unwrap();
    let cleared = editor.clear_release_edit(form).await.unwrap();
    let mut form = text(cleared, CandidateEditField::AlbumTitle, "Album Title");
    form.edit.album_person_assignments =
        Credited::plain_list([PersonAssignment::named("Person Name")]);
    let tracks: Vec<String> = form.edit.tracks.iter().map(|track| track.id.clone()).collect();
    for track in tracks {
        let title = bae_import::TrackChange::Title("Track Title".to_string());
        form = form.with_track_change(track, title).unwrap();
    }
    editor.save_release_edit(form, GonePick::Refuse, LostTrackData::Accept, None).await.unwrap();
}

/// The values of another catalog release, which has one disc fewer, taken for
/// the release.
async fn applied(library: &TestLibrary, fakes: &FakeCatalogs, release: &str) {
    let other = bae_catalogs::test_releases::discogs_test_release("one disc", "Album", &TRACKS);
    let link = PressingLink {
        record: LookupRef::new(LookupCatalog::Discogs, fakes.seed_discogs_test_release(other)),
        partners: Vec::new(),
    };
    let editor = library.release_editor();
    let form = editor.open_release_edit(release).await.unwrap();
    let steps = bae_import::CatalogApplySteps::unread();
    let form = editor.apply_release_edit_catalog(form, &link, &steps).await.unwrap();
    editor.save_release_edit(form, GonePick::Refuse, LostTrackData::Accept, None).await.unwrap();
}

/// The release's CUE sheet bound to another audio file of the release, and then
/// ignored and bound to none, which leaves the release a track for each audio
/// file.
async fn sheeted(library: &TestLibrary, files: &TestFolder, release: &str) {
    let held = library.records().get_files_for_release(release).await.unwrap();
    let file = |name: &str| held.iter().find(|file| file.original_filename == name).unwrap();
    let (sheet, image) = (file(SHEET).id.clone(), file(IMAGE));
    let id = bae_util::test_ids::test_uuid("the release's other audio file");
    let mut other = bae_records::NewReleaseFile::new(
        release,
        "other.flac",
        image.content_type.clone(),
        bae_records::ReleaseFileRole::Audio,
        id.clone(),
        library.store().now_utc(),
    );
    other.source_audio = image
        .source_audio
        .clone()
        .map(|audio| bae_records::source_audio::SourceAudioFile { layout: None, ..audio });
    let original = files.path().join("other.flac");
    files.copy_fixture(bae_audio::test_fixtures::cue_flac_dir().join(IMAGE), &original);
    library.records().insert_files_for_test(vec![(other, original)]).await.unwrap();

    saved(library, release, |form| {
        form.with_sheet_file(sheet.clone(), IMAGE.to_string(), Some(id))
    })
    .await;
    saved(library, release, |form| {
        let ignored = form.with_sheet_place(sheet.clone(), SheetPlace::Ignored).unwrap();
        ignored.with_sheet_file(sheet, IMAGE.to_string(), None)
    })
    .await;
}

/// The release filed under a new album, and then under one that the library
/// has.
async fn filed(library: &TestLibrary, release: &str) {
    for pick in [AlbumPick::New, AlbumPick::Album { album_id: credited_album(8) }] {
        saved(library, release, |mut form| {
            form.album_pick = pick;
            form
        })
        .await;
    }
    library.records().set_album_primary_release(&credited_album(8), release).await.unwrap();
    let changed = library
        .records()
        .change_release_pressing_facts(release, |facts| {
            *facts = bae_types::pressing::made_of(bae_types::pressing::Medium::Cd, 2);
        })
        .await;
    assert!(changed.unwrap());
}

/// The release's cover, and the covers that the catalogs offer for it.
async fn covered(library: &GrownLibrary, opened: &TestLibrary, release: &str) {
    opened.records().write_cover(test_cover(release, b"another cover")).await.unwrap();
    let lists = test_cover_lists(&library.store);
    let mut releases: Vec<String> = (0..MORE_COVER_LISTS_THAN_KEPT)
        .map(|number| test_uuid(&format!("release with covers {number}")))
        .collect();
    let album = test_uuid("album with covers");
    let mut others = RecordsFixture::new().album(&album, "Album With Covers", None, &[&person()]);
    for release in &releases {
        others = others.release(&album, release);
    }
    others.write(opened.records()).await;
    releases.extend([release.to_string(), release.to_string()]);
    for release in &releases {
        let offered = vec![super::files::cover("https://covers.test/offered")];
        lists.replace(release, Some(offered)).await.unwrap();
    }
    lists.mark_opened(release).await.unwrap();
}
