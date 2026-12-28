//! A release editor's form and its live parts: what a save and Cancel hand
//! the editor, and the parts following the library while the editor is open.

use super::release_edit_tests::{insert_editable_tracks, titled};
use super::*;
use crate::manager::tests::*;
use bae_util::test_channels::HANG_GUARD;

/// A library holding one release of two tracks, and its id.
async fn release_of_two_tracks(manager: &LibraryManager) -> String {
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    insert_editable_tracks(manager, &release.id, 2).await;
    release.id
}

#[tokio::test]
async fn a_save_returns_the_form_opened_on_what_it_saved() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let form = editor.open_release_edit(&release_id).await.unwrap();

    let saved = editor
        .save_release_edit(
            titled(form, "Saved Title"),
            bae_import::GonePick::Unpick,
            bae_import::LostTrackData::Refuse,
            None,
        )
        .await
        .unwrap();

    assert_eq!(saved.edit.album_title, "Saved Title");
    assert!(!saved.changed(), "the saved form opened on what it saved");
    editor
        .save_release_edit(
            titled(saved, "Saved Again"),
            bae_import::GonePick::Unpick,
            bae_import::LostTrackData::Refuse,
            None,
        )
        .await
        .unwrap();
}

/// Why the form of a two-track release refused `change` to a row it does not
/// have.
async fn refusal_of_a_missing_row(change: bae_import::TrackChange) -> bae_import::ImportError {
    let (test, _temp_dir) = setup_test_manager().await;
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(test.library.manager()).await;
    let form = editor.open_release_edit(&release_id).await.unwrap();

    form.with_track_change("no-row".to_string(), change).expect_err("no such row")
}

#[tokio::test]
async fn a_title_for_a_track_row_the_form_lacks_is_refused_as_a_gone_row() {
    let change = bae_import::TrackChange::Title("Track Title".to_string());

    let refused = refusal_of_a_missing_row(change).await;

    assert!(matches!(refused, bae_import::ImportError::TypedRowGone(_)), "{refused}");
}

#[tokio::test]
async fn a_change_of_artists_for_a_track_row_the_form_lacks_changed_meanwhile() {
    let guest = bae_import::Credited::plain(bae_import::PersonAssignment::named("Guest Artist"));
    let change = bae_import::TrackChange::Artists(bae_import::CreditsEdit::Add(guest));

    let refused = refusal_of_a_missing_row(change).await;

    assert_eq!(refused.category(), bae_diagnostics::UiErrorCategory::ChangedMeanwhile, "{refused}");
}

/// The row of a track a save adds takes the id of the audio file the track
/// plays, and the track takes the album's artists, so a change of the artists
/// under an audio file's id is refused.
#[tokio::test]
async fn an_added_track_refuses_a_change_of_its_artists() {
    let (test, _temp_dir) = setup_test_manager().await;
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(test.library.manager()).await;
    let form = editor.open_release_edit(&release_id).await.unwrap();
    let audio_file_id = form.opened.display.tracks[0].source.file_id.clone();
    let guest = bae_import::Credited::plain(bae_import::PersonAssignment::named("Guest Artist"));
    let change = bae_import::TrackChange::Artists(bae_import::CreditsEdit::Add(guest));

    let refused =
        form.with_track_change(audio_file_id, change).expect_err("an added track's artists");

    assert!(
        matches!(
            refused,
            bae_import::ImportError::FormTrack(bae_import::FormTrackRefusal::ArtistsOfAddedRow(_))
        ),
        "{refused}"
    );
}

#[tokio::test]
async fn opening_again_reads_the_release_as_it_is() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let opened = editor.open_release_edit(&release_id).await.unwrap();
    let other = editor.open_release_edit(&release_id).await.unwrap();
    editor
        .save_release_edit(
            titled(other, "Written Elsewhere"),
            bae_import::GonePick::Unpick,
            bae_import::LostTrackData::Refuse,
            None,
        )
        .await
        .unwrap();

    let reopened = editor.open_release_edit(&release_id).await.unwrap();

    assert_eq!(reopened.edit.album_title, "Written Elsewhere");
    assert!(!reopened.changed());
    assert_ne!(reopened.edit, opened.edit);
}

/// Pull `part` until its value holds `wanted`.
async fn until<Part: Send + 'static>(
    part: &bae_import::LiveReleaseEditPart<Part>,
    what: &str,
    wanted: impl Fn(&Part) -> bool,
) {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            if wanted(&part.next().await.expect("the part reads")) {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the live part never showed {what}"));
}

/// A credit that is new, with the library artists of its name that it suggests.
fn new_suggesting(suggested: Vec<bae_records::ExistingPerson>) -> bae_import::PersonStanding {
    let suggested: Vec<_> = suggested
        .into_iter()
        .map(|artist| bae_import::SuggestedPerson { artist, image: None })
        .collect();
    bae_import::PersonStanding::New { suggested: (!suggested.is_empty()).then_some(suggested) }
}

/// `part` set to `form`.
fn set_to<Part: Send + 'static>(
    part: bae_import::LiveReleaseEditPart<Part>,
    form: &bae_import::ReleaseEditForm,
) -> bae_import::LiveReleaseEditPart<Part> {
    part.set(Some(form.clone())).expect("the part takes the form");
    part
}

#[tokio::test]
async fn the_live_draft_suggests_an_artist_the_library_gains_without_an_edit() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let mut form = editor.open_release_edit(&release_id).await.unwrap();
    form.edit.set_album_people(vec![bae_import::Credited::plain(
        bae_import::PersonAssignment::named("Newcomer"),
    )]);
    let artists = set_to(editor.subscribe_release_edit_album_artists(), &form);
    let stands = |wanted: bae_import::PersonStanding| {
        move |field: &Option<bae_import::ArtistField>| {
            field.as_ref().is_some_and(|field| {
                field.credits.iter().map(|credit| &credit.standing).eq([&wanted])
            })
        }
    };
    until(&artists, "the credit as new", stands(new_suggesting(vec![]))).await;

    let newcomer = bae_records::DbPerson {
        id: bae_util::test_ids::test_uuid("4f0c6d2e-0b8a-4a57-9a0e-6f3c2b1d7e55"),
        name: "Newcomer".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    manager.records.insert_person(&newcomer).await.unwrap();

    until(
        &artists,
        "the credit as new, suggesting the library's artist of its name",
        stands(new_suggesting(vec![bae_records::ExistingPerson::from(newcomer)])),
    )
    .await;
}

/// An artist the library holds for one other album's release alone, and
/// that release's id: deleting the release deletes the artist.
async fn person_of_its_own_release(
    manager: &LibraryManager,
    name: &str,
) -> (bae_records::DbPerson, String) {
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    let artist = bae_records::DbPerson {
        id: bae_util::test_ids::test_uuid("7d2a4c1e-5b3f-4e8a-9c6d-2f1e0a9b8c7d"),
        name: name.to_string(),
        sort_name: Some(format!("{name}, Sorted")),
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    manager.records.insert_person(&artist).await.unwrap();
    manager
        .records
        .insert_album_person(&bae_records::DbAlbumPerson::new(
            &coven::UuidIds,
            &album.id,
            &artist.id,
            0,
            time::UtcDateTime::now(),
        ))
        .await
        .unwrap();
    (artist, release.id)
}

/// A form of a release whose one album artist is `artist`, picked.
async fn form_crediting(
    manager: &LibraryManager,
    editor: &bae_import::ReleaseEditor,
    artist: &bae_records::DbPerson,
) -> bae_import::ReleaseEditForm {
    let release_id = release_of_two_tracks(manager).await;
    let mut form = editor.open_release_edit(&release_id).await.unwrap();
    form.edit.set_album_people(vec![bae_import::Credited::plain(
        bae_import::PersonAssignment::picked(bae_records::ExistingPerson::from(artist.clone())),
    )]);
    form
}

/// The first credit of `form`'s album artist field, as an edit of it names it.
async fn first_album_credit(
    editor: &bae_import::ReleaseEditor,
    form: &bae_import::ReleaseEditForm,
) -> bae_import::CreditPlace {
    let field = editor.release_edit_parts(form).await.album_people;
    let credit = &field.expect("the form credits an album artist").credits[0];
    bae_import::CreditPlace { at: 0, artist: credit.credited.artist.clone() }
}

async fn rename(manager: &LibraryManager, artist: &bae_records::DbPerson, name: &str) {
    let edit = bae_records::PersonEdit {
        name: Some(bae_records::NameEdit {
            name: bae_store::EnteredName::parse(name).unwrap(),
            source: None,
        }),
        ..Default::default()
    };
    manager.records.edit_person(&artist.id, edit).await.unwrap();
}

#[tokio::test]
async fn an_artist_renamed_while_the_editor_is_open_is_removed_from_its_field() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let (artist, _) = person_of_its_own_release(manager, "Early Name").await;
    let form = form_crediting(manager, editor, &artist).await;
    rename(manager, &artist, "Later Name").await;

    let shown = first_album_credit(editor, &form).await;
    let form = form.with_album_people_edit(bae_import::CreditsEdit::Remove(shown));

    assert_eq!(form.edit.album_person_assignments, vec![]);
}

#[tokio::test]
async fn an_artist_renamed_while_the_editor_is_open_is_replaced_in_its_field() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let (artist, _) = person_of_its_own_release(manager, "Early Name").await;
    let form = form_crediting(manager, editor, &artist).await;
    rename(manager, &artist, "Later Name").await;
    let other = bae_records::ExistingPerson {
        person_id: bae_util::test_ids::test_uuid("0b1d7c52-2f0a-4d6e-8a3b-9c4e5f6a7b8c"),
        name: "Other Artist".to_string(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    };

    let shown = first_album_credit(editor, &form).await;
    let form = form.with_album_people_edit(bae_import::CreditsEdit::Replace {
        credit: shown,
        artist: other.clone(),
    });

    assert_eq!(
        form.edit.album_person_assignments,
        vec![bae_import::Credited::plain(bae_import::PersonAssignment::picked(other))]
    );
}

#[tokio::test]
async fn an_artist_deleted_while_the_editor_is_open_is_removed_from_its_field() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let (artist, other_release) = person_of_its_own_release(manager, "Departed Artist").await;
    let form = form_crediting(manager, editor, &artist).await;
    manager.delete_release(&other_release).await.unwrap();

    let shown = first_album_credit(editor, &form).await;
    assert!(matches!(shown.artist, bae_import::PersonAssignment::Credit { .. }));
    let form = form.with_album_people_edit(bae_import::CreditsEdit::Remove(shown));

    assert_eq!(form.edit.album_person_assignments, vec![]);
}

#[tokio::test]
async fn an_artist_the_form_picked_shows_and_saves_as_a_new_credit_once_deleted() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let (artist, other_release) = person_of_its_own_release(manager, "Departed Artist").await;
    let mut form = editor.open_release_edit(&release_id).await.unwrap();
    let picked = || {
        vec![bae_import::Credited::plain(bae_import::PersonAssignment::picked(
            bae_records::ExistingPerson::from(artist.clone()),
        ))]
    };
    form.edit.set_album_people(picked());
    let track_id = form.edit.tracks[0].id.clone();
    let credit = bae_import::CreditsEdit::Add(picked().remove(0));
    assert!(form.edit.change_track(&track_id, bae_import::TrackChange::Artists(credit)));
    let artists = set_to(editor.subscribe_release_edit_album_artists(), &form);
    let tracks = set_to(editor.subscribe_release_edit_tracks(), &form);
    let stands = |wanted: bae_import::PersonStanding| {
        move |field: &Option<bae_import::ArtistField>| {
            field.as_ref().is_some_and(|field| {
                field.credits.iter().map(|credit| &credit.standing).eq([&wanted])
            })
        }
    };
    let own_field = |sides: &Option<Vec<bae_import::TrackTableSide>>| {
        sides.iter().flatten().flat_map(bae_import::TrackTableSide::rows).find_map(|row| match &row
            .artist
        {
            bae_import::TrackArtistDisplay::Own(field) => Some(field.clone()),
            _ => None,
        })
    };
    let library = bae_import::PersonStanding::Library { image: None };
    until(&artists, "the picked album artist", stands(library.clone())).await;
    until(&tracks, "the picked track artist", |sides| stands(library.clone())(&own_field(sides)))
        .await;

    manager.delete_release(&other_release).await.unwrap();
    assert_eq!(manager.records.find_person_by_id(&artist.id).await.unwrap(), None);

    until(&artists, "the album credit as new", stands(new_suggesting(vec![]))).await;
    until(&tracks, "the track credit as new", |sides| {
        stands(new_suggesting(vec![]))(&own_field(sides))
    })
    .await;
    let sides = editor.release_edit_parts(&form).await.sides;
    let credit = bae_import::Credited::plain(bae_import::PersonAssignment::Credit {
        credit: bae_catalogs::credits::ArtistCredit {
            sort_name: Some("Departed Artist, Sorted".to_string()),
            ..bae_catalogs::credits::ArtistCredit::named("Departed Artist")
        },
    });
    let first_row = sides
        .iter()
        .flatten()
        .flat_map(bae_import::TrackTableSide::rows)
        .next()
        .expect("the release has tracks");
    assert_eq!(
        first_row.track.person_assignments,
        bae_import::TrackPersonAssignments::Explicit(vec![credit])
    );

    // The save writes the credit the editor shows.
    editor
        .save_release_edit(
            form,
            bae_import::GonePick::Unpick,
            bae_import::LostTrackData::Refuse,
            None,
        )
        .await
        .expect("the form saves");
    let album_id = manager.records.find_album_id_for_release(&release_id).await.unwrap().unwrap();
    let credits = manager.records.get_people_for_album(&album_id).await.unwrap();
    let [saved] = credits.as_slice() else { panic!("one album credit: {credits:?}") };
    assert_eq!(saved.artist.name, "Departed Artist");
}

#[tokio::test]
async fn the_live_draft_shows_a_cover_picked_after_it_opened() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let form = editor.open_release_edit(&release_id).await.unwrap();
    let head = set_to(editor.subscribe_release_edit_head(), &form);
    until(&head, "no cover", |head| head.as_ref().is_some_and(|head| head.cover.is_none())).await;

    store_test_cover(manager, &release_id, b"cover").await;

    until(&head, "the cover", |head| {
        head.as_ref()
            .is_some_and(|head| head.cover.as_ref().is_some_and(|cover| cover.id == release_id))
    })
    .await;
}

#[tokio::test]
async fn the_live_draft_names_the_renamed_album() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let album_id = manager.records.find_album_id_for_release(&release_id).await.unwrap().unwrap();
    let form = editor.open_release_edit(&release_id).await.unwrap();
    let filed = set_to(editor.subscribe_release_edit_filed_album(), &form);

    manager.records.rename_album_for_test(&album_id, "Renamed Album").await.unwrap();

    until(&filed, "the album's new title", |album| {
        matches!(
            album,
            Some(bae_import::DraftAlbum::Named {
                line:
                    bae_import::AlbumLine::TitleAlone { title }
                    | bae_import::AlbumLine::TitleAndPeople { title, .. },
                ..
            }) if title == "Renamed Album"
        )
    })
    .await;
}

#[tokio::test]
async fn the_live_draft_is_none_once_the_release_is_deleted() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let form = editor.open_release_edit(&release_id).await.unwrap();
    let head = set_to(editor.subscribe_release_edit_head(), &form);
    until(&head, "the head", Option::is_some).await;

    manager.delete_release(&release_id).await.unwrap();

    until(&head, "no head", Option::is_none).await;
}

/// The first value `part` reads for `form`, so a later write marks it for a
/// rerun only when the write changes what it read.
async fn read_once<Part: Clone + PartialEq + Send + 'static>(
    part: &mut bae_import::tables::EditorPartRead<Part>,
    form: &bae_import::ReleaseEditForm,
) {
    part.requests().set(Some(form.clone())).expect("the part takes the form");
    part.next_inline().await.expect("the part reads").result.expect("the part's first read");
}

/// Each part of the editor reads only what it shows, so a write reruns the
/// reads of what it changed: the album's rename the album the release is filed
/// under alone, a cover the head alone, and a track's title the tracks and no
/// part that shows no track.
#[tokio::test]
async fn a_write_reruns_only_the_editor_parts_that_read_what_it_changed() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let release_id = release_of_two_tracks(manager).await;
    let album_id = manager.records.find_album_id_for_release(&release_id).await.unwrap().unwrap();
    let form = editor.open_release_edit(&release_id).await.unwrap();
    let tables = test.library.import_tables();
    let mut head = tables.subscribe_release_edit_head();
    let mut artists = tables.subscribe_release_edit_album_artists();
    let mut tracks = tables.subscribe_release_edit_tracks();
    let mut files = tables.subscribe_release_edit_files();
    let mut images = tables.subscribe_release_edit_images();
    let mut filed = tables.subscribe_release_edit_filed_album();
    let mut to_read = tables.subscribe_release_edit_files_to_read();
    read_once(&mut head, &form).await;
    read_once(&mut artists, &form).await;
    read_once(&mut tracks, &form).await;
    read_once(&mut files, &form).await;
    read_once(&mut images, &form).await;
    read_once(&mut filed, &form).await;
    read_once(&mut to_read, &form).await;
    // The parts, in the order above, that the last write marked for a rerun.
    macro_rules! marked {
        () => {
            [
                head.is_marked_for_rerun(),
                artists.is_marked_for_rerun(),
                tracks.is_marked_for_rerun(),
                files.is_marked_for_rerun(),
                images.is_marked_for_rerun(),
                filed.is_marked_for_rerun(),
                to_read.is_marked_for_rerun(),
            ]
        };
    }
    assert_eq!(marked!(), [false; 7]);

    manager.records.rename_album_for_test(&album_id, "Renamed Album").await.unwrap();
    assert_eq!(
        marked!(),
        [false, false, false, false, false, true, false],
        "an album's rename reruns the filed album alone"
    );
    filed.next_inline().await.expect("the part reads").result.unwrap();

    store_test_cover(manager, &release_id, b"cover").await;
    assert_eq!(
        marked!(),
        [true, false, false, false, false, false, false],
        "a cover reruns the head alone"
    );
    head.next_inline().await.expect("the part reads").result.unwrap();

    manager.records.rename_track_for_test(&form.edit.tracks[0].id, "Renamed Track").await.unwrap();
    let [_, artists, tracks, _, images, filed, to_read] = marked!();
    assert!(tracks, "a track's rename reruns the tracks");
    assert!(
        !artists && !images && !filed && !to_read,
        "and no part that shows no track: artists {artists}, images {images}, filed {filed}, files to read {to_read}"
    );
}
